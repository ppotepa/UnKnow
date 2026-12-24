//! The fine choices of a person's look: the exact cut, headgear and garment, the marks of their life and the shape of
//! their face.

/// The cut of the hair.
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

/// The headgear.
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

/// The garment; a jerkin or mail worn over it is `BodyWear`.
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
