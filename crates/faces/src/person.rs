//! From the game's description of a person to the engine's.

use art::people::{self, Accessory, Age, BodyWear, FacialHair, Garment, Gear, Mood, Pattern};
use present::palette::{self as pal, PALETTES};
use procedural_characters::character as pc;
use procedural_characters::character::{Beard, Color, Cut, Feeling, Hat, Head, Neckline, Neckwear, Outfit, Over, Pose, Wear, Weave};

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

/// The shades of the four eye colours: brown, blue-green, blue, green.
const IRIS: [[u32; 4]; 4] = [[0x4a3126, 0x6b4730, 0x8a6244, 0x3a2620], [0x52736d, 0x63827a, 0x798078, 0x445c58], [0x526b85, 0x6f8494, 0x3f5a7d, 0x7f95a8], [0x596b42, 0x718250, 0x85885b, 0x46533a]];

fn cut(of: people::Cut) -> Cut {
    use people::Cut as C;
    match of {
        C::Buzz => Cut::Buzz,
        C::Crop => Cut::Crop,
        C::SidePart => Cut::SidePart,
        C::Tousled => Cut::Pixie,
        C::CloseCurls => Cut::CloseCurls,
        C::Curls => Cut::Curls,
        C::Bowl => Cut::Bowl,
        C::ShavedSides => Cut::Undercut,
        C::Long => Cut::Long,
        C::Waves => Cut::Waves,
        C::Ringlets => Cut::Ringlets,
        C::CentrePart => Cut::CentrePart,
        C::HalfUp => Cut::HalfUp,
        C::Bob => Cut::Bob,
        C::Ponytail => Cut::Ponytail,
        C::HighTail => Cut::HighTail,
        C::Braid => Cut::Braid,
        C::TwinBraids => Cut::TwinBraids,
        C::Crown => Cut::Crown,
        C::LowBun => Cut::LowBun,
        C::Bun => Cut::Bun,
        C::Receding => Cut::Receding,
        C::Tonsure => Cut::Tonsure,
        C::Forelock => Cut::Forelock,
        C::Shaved => Cut::Shaved,
    }
}

/// The headgear with its colour.
fn hat(who: &people::Person) -> Option<(Hat, Color)> {
    // The working clothes of a person made from a seed may bring their own.
    let gear = match (who.gear, who.outfit) {
        (Gear::None, people::Outfit::StrawHat) => Gear::Straw,
        (Gear::None, people::Outfit::Hood) => Gear::Hood,
        (own, _) => own,
    };
    let (dark, light) = (color(pal::CLOTH_DARK + who.head_color % 8), color(pal::CLOTH + who.head_color % 8));
    Some(match gear {
        Gear::None => return None,
        Gear::Coif => (Hat::Coif, color(pal::PLASTER)),
        Gear::Kerchief => (Hat::Kerchief, light),
        Gear::Headscarf => (Hat::Headscarf, light),
        Gear::Hood => (Hat::Hood, dark),
        Gear::FeltCap => (Hat::FeltCap, dark),
        Gear::Beret => (Hat::Beret, dark),
        Gear::Brimmed => (Hat::Brimmed, dark),
        Gear::Straw => (Hat::Straw, color(pal::THATCH + 2)),
        Gear::Helmet => (Hat::Helmet, color(pal::ROCK)),
    })
}

fn beard(of: FacialHair) -> Option<Beard> {
    Some(match of {
        FacialHair::None => return None,
        FacialHair::Stubble => Beard::Stubble,
        FacialHair::Beard => Beard::Full,
        FacialHair::Moustache => Beard::Moustache,
        FacialHair::LongMoustache => Beard::LongMoustache,
        FacialHair::Sideburns => Beard::Sideburns,
        FacialHair::Goatee => Beard::Goatee,
        FacialHair::Trimmed => Beard::Trimmed,
        FacialHair::LongBeard => Beard::Long,
        FacialHair::BraidedBeard => Beard::Braided,
    })
}

/// The garment with its colour; armour is worn in its place.
fn outfit(who: &people::Person) -> (Outfit, Color) {
    let cloth = color(who.cloth_color());
    match who.body {
        BodyWear::Mail => return (Outfit::Mail, color(pal::ROCK)),
        BodyWear::Jerkin => return (Outfit::Jerkin, color(pal::WOOD + 1)),
        BodyWear::Nothing => {}
    }
    let garment = match who.garment {
        Garment::Shirt => Outfit::Plain(if who.woman { Neckline::Scoop } else { Neckline::Crew }),
        Garment::Tunic => Outfit::Tunic,
        Garment::LacedShirt => Outfit::LacedShirt,
        Garment::Kaftan => Outfit::Kaftan,
        Garment::Gown => Outfit::Gown,
        Garment::Robe => Outfit::Robe,
        Garment::FurCoat => Outfit::FurCoat,
    };
    (garment, cloth)
}

fn wear(who: &people::Person) -> Wear {
    let plain = Wear::default();
    let (over, over_color) = match who.outfit {
        people::Outfit::Plain | people::Outfit::StrawHat | people::Outfit::Hood => (None, plain.over_color),
        people::Outfit::Apron => (Some(Over::Apron), color(pal::PLASTER)),
        people::Outfit::LeatherApron => (Some(Over::LeatherApron), color(pal::DOOR)),
        people::Outfit::Smock => (Some(Over::Smock), color(pal::PLASTER + 1)),
        people::Outfit::Tabard => (Some(Over::Tabard), color(pal::PAPER)),
        people::Outfit::Waistcoat => (Some(Over::Waistcoat), color(pal::WOOD)),
    };
    let (neck, neck_color) = match who.accessory {
        Accessory::Nothing => (None, plain.neck_color),
        Accessory::Pouch => (Some(Neckwear::Strap), color(pal::DOOR)),
        Accessory::Scarf => (Some(Neckwear::Scarf), color(pal::TRIM + who.head_color % 8)),
        Accessory::Tape => (Some(Neckwear::Tape), color(pal::PAPER)),
        Accessory::Chain => (Some(Neckwear::Chain), color(pal::ACCENT)),
    };
    let weave = match who.pattern {
        Pattern::Plain => Weave::Plain,
        Pattern::Stripes => Weave::Stripes,
        Pattern::Check => Weave::Check,
        Pattern::Patches => Weave::Patches,
    };
    Wear { weave, over, over_color, neck, neck_color }
}

/// A hurt on the face. The person's right is the left of the picture.
fn hurt(of: people::Hurt) -> pc::Hurt {
    let part = match of.part {
        people::HurtPart::Brow => pc::HurtPart::Brow,
        people::HurtPart::Cheek => pc::HurtPart::Cheek,
        people::HurtPart::Jaw => pc::HurtPart::Jaw,
        // Under the clothes: only an arm shows, by its sling.
        people::HurtPart::Arm | people::HurtPart::Body | people::HurtPart::Leg => return pc::Hurt::default(),
    };
    pc::Hurt {
        kind: match of.kind {
            people::HurtKind::Bruise => pc::HurtKind::Bruise,
            people::HurtKind::Cut => pc::HurtKind::Cut,
            people::HurtKind::Gore => pc::HurtKind::Gore,
        },
        part,
        side: if of.right { -1.0 } else { 1.0 },
        depth: f64::from(of.depth.min(3)) / 3.0,
        healing: match of.healing {
            people::Healing::Fresh => pc::Healing::Fresh,
            people::Healing::Dressed => pc::Healing::Dressed,
            people::Healing::Scab => pc::Healing::Scab,
            people::Healing::Fading => pc::Healing::Fading,
            people::Healing::Scar => pc::Healing::Scar,
        },
    }
}

fn marks(of: people::Marks) -> pc::Marks {
    let share = |level: u8| f64::from(level.min(3)) / 3.0;
    let slung = of.hurts.iter().find(|h| h.depth > 0 && h.part == people::HurtPart::Arm && h.healing == people::Healing::Dressed);
    pc::Marks {
        scar: share(of.scar),
        bandage: share(of.bandage),
        bruise: share(of.bruise),
        pallor: share(of.pallor),
        rings: share(of.rings),
        hollow: share(of.hollow),
        flush: share(of.flush),
        wet: share(of.wet),
        dirt: share(of.dirt),
        hurts: of.hurts.map(hurt),
        sling: if slung.is_some() { 1.0 } else { 0.0 },
        sling_side: if slung.is_some_and(|h| h.right) { -1.0 } else { 1.0 },
        dirt_kind: match of.dirt_kind {
            people::Dirt::Soot => pc::Dirt::Soot,
            people::Dirt::Flour => pc::Dirt::Flour,
            people::Dirt::Clay => pc::Dirt::Clay,
            people::Dirt::Sawdust => pc::Dirt::Sawdust,
            people::Dirt::Ink => pc::Dirt::Ink,
            people::Dirt::Soil => pc::Dirt::Soil,
        },
    }
}

pub fn of(who: &people::Person, seed: u64) -> pc::Person {
    let child = who.age == Age::Child;
    // A child's face is soft.
    let soft = child || who.woman;
    let (hat, hat_color) = hat(who).unzip();
    let (outfit, top) = outfit(who);
    let build = match who.build {
        people::Build::Slight => pc::Build::Slim,
        people::Build::Average => pc::Build::Athletic,
        people::Build::Stocky => pc::Build::Stocky,
    };
    // What comes down in a family is drawn from the family's number.
    let line = if who.family == 0 { seed } else { 0x4641_4D00 + u64::from(who.family) };
    let slider = |value: i8| f64::from(value.clamp(-2, 2)) / 2.0;
    let traits = pc::Traits {
        name: String::new(),
        gender: if soft { pc::Gender::Female } else { pc::Gender::Male },
        face: pc::Face {
            fatness: match who.build {
                people::Build::Slight => 0.3,
                people::Build::Average => 0.46,
                people::Build::Stocky => 0.74,
            },
            head: if soft { Head::Soft } else { pick(line, 4, &[Head::Narrow, Head::Tapered, Head::Square]) },
            eyebrow: pc::Eyebrow { shape: [3, 1, 2][who.brow as usize % 3], angle: pick(line, 5, &[-3.0, 0.0, 3.0]) },
            eye_size: if child { 1.05 } else { 0.88 },
            ear_size: pick(seed, 6, &[0.6, 0.8, 1.0]),
            nose: pc::Nose { wide: who.nose % 2 == 1, size: if child { 0.6 } else { [0.72, 0.85, 1.0, 1.0][who.nose as usize % 4] }, flip: false },
            freckles: who.freckles,
            shape: pc::Shape {
                bridge: slider(who.shape.bridge),
                lips: slider(who.shape.lips),
                eye_tilt: slider(who.shape.eye_tilt),
                chin: slider(who.shape.chin),
                ears: slider(who.shape.ears),
            },
        },
        build: if child { pc::Build::Slim } else { build },
        stature: if child { pc::Stature::Short } else { pc::Stature::Average },
        cut: cut(who.cut),
        beard: beard(who.facial),
        glasses: None,
        hat,
        outfit: Some(outfit),
        skin: color(who.skin_color()),
        // The engine greys the hair itself, the temples first.
        hair_color: color(who.own_hair_color()),
        iris_color: Color::hex(pick(seed, 7, &IRIS[who.eyes as usize % 4])),
        hat_color,
        top,
        accent: color(if who.trim == 0 { pal::PLASTER + 1 } else { who.trim }),
        wear: wear(who),
        marks: marks(who.marks),
        years: f64::from(who.years),
        family: (who.family != 0).then(|| format!("family/{}", who.family)),
    };
    let mut person = pc::Person::new(&format!("face/{seed}"), 0, traits).expect("the key is not empty");
    // Grey as the words for a stranger have it; the rest of the ageing is the engine's own.
    (person.aging.grey, person.aging.grey_temples) = [(0.0, 0.0), (0.0, 0.7), (0.75, 1.0), (1.0, 1.0)][usize::from(who.grey.min(3))];
    person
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
        Mood::Pain => Pose { blink: rest.blink, ..Pose::of(Feeling::Pain) },
        Mood::Fear => Pose { blink: rest.blink, ..Pose::of(Feeling::Fear) },
        Mood::Sad => Pose { blink: rest.blink, ..Pose::of(Feeling::Sadness) },
        Mood::Ashamed => Pose { blink: rest.blink, ..Pose::of(Feeling::Shame) },
        Mood::Tired => Pose { blink: rest.blink, ..Pose::of(Feeling::Weariness) },
        Mood::Wary => Pose { asym: 90.0, lids: -45.0, gaze: 60.0, smile: -30.0, ..rest },
    }
}
