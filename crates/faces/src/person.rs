//! What the figure takes from the game's description of a person: colours, choices, headgear and clothes.

use art::people::{self, Accessory, BodyWear, Garment, Gear, Pattern};
use present::palette::{self as pal, PALETTES};
use procedural_characters::character::{Color, Hat, Neckline, Neckwear, Outfit, Over, Wear, Weave};

/// The daylight colour of a palette index.
pub(crate) fn color(index: u8) -> Color {
    let c = PALETTES[0].colors[index as usize & 127];
    Color([c.r, c.g, c.b])
}

/// Small choices from the seed, each from its own bits.
pub(crate) fn pick<T: Copy>(seed: u64, salt: u64, pool: &[T]) -> T {
    let mut z = seed.wrapping_add(salt).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z ^= z >> 31;
    pool[(z % pool.len() as u64) as usize]
}

/// The shades of the four eye colours: brown, blue-green, blue, green.
pub(crate) const IRIS: [[u32; 4]; 4] = [[0x4a3126, 0x6b4730, 0x8a6244, 0x3a2620], [0x52736d, 0x63827a, 0x798078, 0x445c58], [0x526b85, 0x6f8494, 0x3f5a7d, 0x7f95a8], [0x596b42, 0x718250, 0x85885b, 0x46533a]];

/// What is on the head: the working clothes of a person made from a seed may bring their own.
pub(crate) fn gear(who: &people::Person) -> Gear {
    match (who.gear, who.outfit) {
        (Gear::None, people::Outfit::StrawHat) => Gear::Straw,
        (Gear::None, people::Outfit::Hood) => Gear::Hood,
        (own, _) => own,
    }
}

/// The headgear with its colour.
pub(crate) fn hat(who: &people::Person) -> Option<(Hat, Color)> {
    let (dark, light) = (color(pal::CLOTH_DARK + who.head_color % 8), color(pal::CLOTH + who.head_color % 8));
    Some(match gear(who) {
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

/// The garment with its colour; armour is worn in its place.
pub(crate) fn outfit(who: &people::Person) -> (Outfit, Color) {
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

pub(crate) fn wear(who: &people::Person) -> Wear {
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
