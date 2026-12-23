//! From the game's description of a person to the engine's.

use art::people::{self, Accessory, Age, BodyWear, FacialHair, HairStyle, HeadWear, Mood};
use present::palette::{self as pal, PALETTES};
use procedural_characters::character as pc;
use procedural_characters::character::{Color, Cut, Hat, Head, Neckline, Outfit, Pose};

pub struct Drawn {
    pub person: pc::Person,
    /// The engine has no bald cut: the hair is left out.
    pub bald: bool,
}

/// The daylight colour of a palette index.
fn color(index: u8) -> Color {
    let c = PALETTES[0].colors[index as usize & 127];
    Color([c.r, c.g, c.b])
}

/// Small choices from the seed, each from its own bits.
fn pick<T: Copy>(seed: u64, salt: u64, pool: &[T]) -> T {
    let mut z = seed.wrapping_add(salt).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z ^= z >> 31;
    pool[(z % pool.len() as u64) as usize]
}

pub fn of(who: &people::Person, seed: u64) -> Drawn {
    let child = who.age == Age::Child;
    // The same rule as the figure's beard: a dress is a woman's, and a child's face is soft.
    let soft = child || who.clothing == people::Clothing::Dress;
    let cut = match who.hair_style {
        HairStyle::Bald => Cut::Buzz,
        HairStyle::Short => pick(seed, 1, &[Cut::Crop, Cut::SidePart, Cut::Pixie]),
        HairStyle::Long => pick(seed, 1, &[Cut::Long, Cut::Waves]),
        HairStyle::Tied | HairStyle::Braid => Cut::Ponytail,
        HairStyle::Curly => Cut::Curls,
        HairStyle::Bun => Cut::Bun,
        HairStyle::Receding => Cut::Buzz,
        HairStyle::LongFringe => Cut::Bob,
        HairStyle::ShavedSides => Cut::Crop,
    };
    let beard = match who.facial {
        _ if who.beard => Some(pc::Beard::Full),
        FacialHair::Beard => Some(pc::Beard::Full),
        FacialHair::Moustache => Some(pc::Beard::Goatee),
        FacialHair::Stubble => Some(pc::Beard::Stubble),
        FacialHair::None => None,
    };
    let straw = who.outfit == people::Outfit::StrawHat;
    let hooded = who.outfit == people::Outfit::Hood;
    let cloth = color(who.cloth_color());
    let (hat, hat_color) = match who.head {
        HeadWear::Helmet => (Some(Hat::Beanie), color(pal::ROCK)),
        HeadWear::Hood => (Some(Hat::Beanie), color(pal::CLOTH + who.head_color % 8)),
        HeadWear::Hat => (Some(pick(seed, 2, &[Hat::Beret, Hat::FlatCap, Hat::Beanie])), color(pal::CLOTH_DARK + who.head_color % 8)),
        HeadWear::Bare if straw => (Some(Hat::Bucket), color(pal::THATCH + 2)),
        HeadWear::Bare if hooded => (Some(Hat::Beanie), color(who.cloth_shade())),
        HeadWear::Bare => (None, cloth),
    };
    let outfit = match who.accessory {
        _ if who.body == BodyWear::Mail => Outfit::Sweater,
        Accessory::Scarf => Outfit::Scarf,
        _ if who.pattern == people::Pattern::Stripes => Outfit::Stripes,
        _ => Outfit::Plain(if soft { Neckline::Scoop } else { pick(seed, 3, &[Neckline::Crew, Neckline::V]) }),
    };
    let top = match who.body {
        BodyWear::Nothing => cloth,
        BodyWear::Jerkin => color(pal::WOOD + 1),
        BodyWear::Mail => color(pal::ROCK),
    };
    let build = match who.build {
        people::Build::Slight => pc::Build::Slim,
        people::Build::Average => pc::Build::Athletic,
        people::Build::Stocky => pc::Build::Stocky,
    };
    let traits = pc::Traits {
        name: String::new(),
        gender: if soft { pc::Gender::Female } else { pc::Gender::Male },
        face: pc::Face {
            fatness: match who.build {
                people::Build::Slight => 0.3,
                people::Build::Average => 0.46,
                people::Build::Stocky => 0.74,
            },
            head: if soft { Head::Soft } else { pick(seed, 4, &[Head::Narrow, Head::Tapered, Head::Square]) },
            eyebrow: pc::Eyebrow { shape: [3, 1, 2][who.brow as usize % 3], angle: pick(seed, 5, &[-3.0, 0.0, 3.0]) },
            eye_size: if child { 1.05 } else { 0.88 },
            ear_size: pick(seed, 6, &[0.6, 0.8, 1.0]),
            nose: pc::Nose { wide: who.nose % 2 == 1, size: if child { 0.6 } else { [0.72, 0.85, 1.0, 1.0][who.nose as usize % 4] }, flip: false },
            freckles: who.freckles,
        },
        build: if child { pc::Build::Slim } else { build },
        stature: if child { pc::Stature::Short } else { pc::Stature::Average },
        cut,
        beard,
        glasses: None,
        hat,
        outfit: Some(outfit),
        skin: color(who.skin_color()),
        hair_color: color(who.hair_color()),
        iris_color: Color::hex([0x4a3126, 0x52736d, 0x526b85, 0x596b42][who.eyes as usize % 4]),
        hat_color: Some(hat_color),
        top,
        accent: color(if who.trim == 0 { pal::PLASTER + 1 } else { who.trim }),
    };
    let person = pc::Person::new(&format!("face/{seed}"), 0, traits).expect("the key is not empty");
    Drawn { person, bald: who.hair_style == HairStyle::Bald && hat.is_none() }
}

/// The face the person makes now: the engine's targets for joy, anger, surprise and distrust, played large because
/// the picture is small.
pub fn pose(who: &people::Person) -> Pose {
    let rest = Pose { blink: if who.blink { 1.0 } else { 0.0 }, ..Pose::default() };
    match who.mood {
        Mood::Neutral => rest,
        Mood::Smile => Pose { smile: 95.0, lids: -14.0, cheek: 60.0, open: 14.0, ..rest },
        Mood::Frown => Pose { smile: -85.0, worry: -100.0, brow: -40.0, tension: 40.0, ..rest },
        Mood::Surprise => Pose { brow: 95.0, worry: 60.0, lids: 70.0, open: 55.0, jaw: Some(60.0), round: 40.0, ..rest },
        Mood::Wary => Pose { asym: 90.0, lids: -45.0, gaze: 60.0, smile: -30.0, ..rest },
    }
}
