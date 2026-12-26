//! A person's signature: the one place where their record (look, age, trade, goods, health, kin) becomes the art
//! crate's description, from which the street figure and both portraits are drawn. It is a pure function: the same
//! record always gives the same description, and each fact changes only the layers it belongs to.
//!
//! What the record has no field for is drawn from the person's id. The words for a stranger (`looks.rs`) come from the
//! same `world::Look`, so a cut is picked only among those of the look's kind: short, long, balding or covered.

use art::people::{Accessory, Age, Bearing, BodyWear, Build, Cut, Dirt, FacialHair, Garment, Gear, Healing, Held, Hurt, HurtKind, HurtPart, Marks, Mood, Outfit, Pattern, Person, Shape};
use kernel::PersonId;
use overmind::wounds;
use present::palette as pal;
use world::items::{Holdings, Item};
use world::{Kin, Look, Sex};

/// How old the player's character is.
pub(crate) const PLAYER_AGE: u8 = 28;

/// A small mix of a person's id, for the parts of a look the record has no field for.
fn mix(id: PersonId) -> u64 {
    let mut z = (id.0 as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// One choice of a person, each kind of choice (`salt`) independent of the others.
fn pick<T: Copy>(id: PersonId, salt: u64, pool: &[T]) -> T {
    let z = (mix(id) ^ salt.wrapping_mul(0xD6E8_FEB8_6659_FD93)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    pool[((z >> 32) % pool.len() as u64) as usize]
}

/// How well off a person's household is, by what each of them is worth.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Means {
    Poor,
    Middling,
    Wealthy,
}

/// Below the first estate a person is poor, from the second wealthy. Of the residents of generated towns on their first
/// day about one in nine is poor and one in four wealthy (`the_means_split_a_town`); the newcomer's coins and loaf are
/// above the first.
const ESTATES: [u32; 2] = [36, 95];

fn means_of(estate: u32) -> Means {
    match estate {
        e if e < ESTATES[0] => Means::Poor,
        e if e < ESTATES[1] => Means::Middling,
        _ => Means::Wealthy,
    }
}

/// What a person's things and coins are worth together. Buying a thing at its price changes nothing.
fn worth(goods: &Holdings) -> u32 {
    let things = Item::ALL.iter().map(|&item| u32::from(goods.count(item)).saturating_mul(item.base()));
    things.fold(goods.coins, u32::saturating_add)
}

/// What the record knows of a person beyond their look and goods.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Facts<'a> {
    pub trade: &'a str,
    /// What each of the household is worth, on the mean.
    pub estate: u32,
    /// What their life leaves on them now.
    pub marks: Marks,
    /// The one the family takes its face from; None for a person without kin.
    pub family: Option<PersonId>,
    /// Man or woman, as the world says.
    pub sex: Sex,
    /// Has a husband or a wife.
    pub wed: bool,
}

impl Default for Facts<'_> {
    /// A person of whom nothing but the look is known: middling, healthy.
    fn default() -> Self {
        Facts { trade: "", estate: 60, marks: Marks::default(), family: None, sex: Sex::Man, wed: false }
    }
}

/// The description from the look, age and goods alone (the defaults of `Facts`).
#[cfg(test)]
pub(crate) fn person_of(id: PersonId, look: Look, age: u8, goods: &Holdings) -> Person {
    person_with(id, look, age, goods, &Facts::default())
}

/// What a trade wears: over the garment, on the head when the head is covered, beside the garment, and the garment
/// itself when the trade has one of its own.
#[derive(Clone, Copy, Default)]
struct TradeWear {
    over: Outfit,
    gear: Option<Gear>,
    beside: Option<Accessory>,
    garment: Option<Garment>,
}

fn trade_wear(trade: &str) -> TradeWear {
    let none = TradeWear::default();
    match trade {
        "smith" => TradeWear { over: Outfit::LeatherApron, gear: Some(Gear::Kerchief), garment: Some(Garment::Shirt), ..none },
        "host" | "cook" | "baker" => TradeWear { over: Outfit::Apron, gear: Some(Gear::Coif), ..none },
        "potter" => TradeWear { over: Outfit::Apron, gear: Some(Gear::Kerchief), ..none },
        "keeper" | "stallkeeper" => TradeWear { over: Outfit::Waistcoat, gear: Some(Gear::Brimmed), beside: Some(Accessory::Pouch), garment: Some(Garment::LacedShirt) },
        "carpenter" | "cooper" => TradeWear { over: Outfit::Smock, gear: Some(Gear::FeltCap), ..none },
        "farmer" => TradeWear { gear: Some(Gear::Straw), ..none },
        "weaver" | "basketmaker" => TradeWear { gear: Some(Gear::Kerchief), beside: Some(Accessory::Scarf), ..none },
        "tailor" => TradeWear { gear: Some(Gear::Beret), beside: Some(Accessory::Tape), garment: Some(Garment::LacedShirt), ..none },
        "clerk" => TradeWear { gear: Some(Gear::Beret), garment: Some(Garment::Kaftan), ..none },
        "acolyte" => TradeWear { gear: Some(Gear::Hood), garment: Some(Garment::Robe), ..none },
        "warden" => TradeWear { over: Outfit::Tabard, gear: Some(Gear::Helmet), ..none },
        "newcomer" => TradeWear { beside: Some(Accessory::Pouch), ..none },
        _ => none,
    }
}

/// How the work of a life has taught a person to move; the wealthy whose hands are clean take their time.
fn bearing_of(trade: &str, means: Means) -> Bearing {
    match trade {
        "warden" => Bearing::Guard,
        "smith" | "carpenter" | "cooper" | "potter" | "farmer" => Bearing::Labourer,
        _ if means == Means::Wealthy => Bearing::Proud,
        "host" | "cook" | "baker" | "keeper" | "stallkeeper" => Bearing::Trader,
        "clerk" | "acolyte" => Bearing::Scholar,
        _ => Bearing::Plain,
    }
}

/// The cut and the headgear, within the kind the look names; a wife mostly covers her head.
fn head_of(id: PersonId, look: Look, woman: bool, wed: bool, means: Means, trade: &str, wear: &TradeWear) -> (Cut, Gear) {
    use Cut::*;
    let short: &[Cut] = if woman { &[Bob, Crown, LowBun, Bun, Braid, Tousled, Curls, CloseCurls] } else { &[Buzz, Crop, SidePart, Tousled, CloseCurls, Curls, Bowl, ShavedSides] };
    let long: &[Cut] = if woman {
        &[Long, Waves, Ringlets, CentrePart, HalfUp, Ponytail, HighTail, Braid, TwinBraids, Crown, LowBun, Bun]
    } else {
        &[Long, Waves, Ringlets, CentrePart, Bob, Ponytail, Braid]
    };
    let (cut, gear) = match look.hair_style % 4 {
        0 | 1 => {
            let cut = pick(id, 1, if look.hair_style % 4 == 0 { short } else { long });
            // The field has the sun in the eyes whatever the hair is.
            (cut, if trade == "farmer" && pick(id, 2, &[true, false, false]) { Gear::Straw } else { Gear::None })
        }
        // Only a man balds.
        2 if !woman => (pick(id, 1, &[Receding, Tonsure, Forelock, Shaved]), Gear::None),
        _ => {
            let own: &[Gear] = match (woman, means) {
                (true, Means::Poor) => &[Gear::Kerchief, Gear::Headscarf, Gear::Hood],
                (true, _) => &[Gear::Kerchief, Gear::Headscarf, Gear::Coif, Gear::Brimmed],
                (false, Means::Poor) => &[Gear::Hood, Gear::FeltCap, Gear::Coif],
                (false, _) => &[Gear::FeltCap, Gear::Beret, Gear::Brimmed, Gear::Hood],
            };
            let gear = wear.gear.filter(|_| pick(id, 2, &[true, true, false])).unwrap_or(pick(id, 3, own));
            (pick(id, 1, if woman { long } else { short }), gear)
        }
    };
    if woman && wed && pick(id, 15, &[true, true, false]) {
        (cut, pick(id, 16, &[Gear::Kerchief, Gear::Headscarf, Gear::Coif]))
    } else {
        (cut, gear)
    }
}

fn facial_of(id: PersonId, years: u8) -> FacialHair {
    use FacialHair::*;
    let h = mix(id);
    if (h >> 16) % 5 < 2 {
        pick(id, 4, if years >= 40 { &[Beard, Trimmed, Goatee, LongBeard, BraidedBeard] } else { &[Beard, Trimmed, Trimmed, Goatee] })
    } else if (h >> 56).is_multiple_of(3) {
        pick(id, 5, &[Stubble, Moustache, LongMoustache, Sideburns])
    } else {
        None
    }
}

fn garment_of(id: PersonId, kind: Garment, means: Means) -> Garment {
    match (kind, means) {
        (Garment::Tunic, Means::Poor) => pick(id, 6, &[Garment::Shirt, Garment::Tunic]),
        (Garment::Tunic, _) => pick(id, 6, &[Garment::Tunic, Garment::LacedShirt]),
        (Garment::Kaftan, Means::Wealthy) => pick(id, 6, &[Garment::Kaftan, Garment::FurCoat]),
        (other, _) => other,
    }
}

/// The settings of a feature, the middle one the most common.
const SLIDER: [i8; 6] = [-2, -1, 0, 0, 1, 2];

/// The description of a person from their record: `look` and `age` as the world has them, `goods` for what is worn on
/// the body (a jerkin; a coat shows as mail, the grey armour the crate has) and wielded.
pub(crate) fn person_with(id: PersonId, look: Look, age: u8, goods: &Holdings, facts: &Facts) -> Person {
    let h = mix(id);
    let years = age;
    let age = match years {
        0..=15 => Age::Child,
        16..=59 => Age::Adult,
        _ => Age::Old,
    };
    let adult = age != Age::Child;
    let means = means_of(facts.estate);
    let poor = means == Means::Poor;
    let kind = [Garment::Tunic, Garment::Tunic, Garment::Kaftan, Garment::Gown, Garment::Gown, Garment::Robe][(h % 6) as usize];
    let woman = facts.sex == Sex::Woman;
    // A gown is a woman's.
    let kind = if !woman && kind == Garment::Gown { Garment::Tunic } else { kind };
    let wear = if adult { trade_wear(facts.trade) } else { TradeWear::default() };
    let (cut, gear) = head_of(id, look, woman, facts.wed, means, facts.trade, &wear);
    let grown_woman = woman && adult;
    let garment = match wear.garment {
        // A gown stays a gown under an apron or a waistcoat.
        Some(own) if !grown_woman && kind != Garment::Gown || matches!(own, Garment::Robe | Garment::Kaftan) => own,
        // A grown woman wears a gown, or the fur of the wealthy.
        _ if grown_woman => match garment_of(id, kind, means) {
            Garment::FurCoat => Garment::FurCoat,
            _ => Garment::Gown,
        },
        _ => garment_of(id, kind, means),
    };
    let trim = if poor { 0 } else { pal::TRIM + ((h >> 53) % 8) as u8 };
    let pattern = if poor {
        pick(id, 8, &[Pattern::Patches, Pattern::Plain])
    } else {
        [Pattern::Plain, Pattern::Stripes, Pattern::Check, Pattern::Plain][((h >> 51) % 4) as usize]
    };
    // The nose and the brow come down in the family; the id's own without one.
    let root = facts.family.unwrap_or(id);
    let line = mix(root);
    Person {
        build: [Build::Slight, Build::Average, Build::Stocky][(look.build % 3) as usize],
        age,
        woman,
        years,
        skin: look.skin % 4,
        cut,
        hair: look.hair % 8,
        grey: crate::looks::greying(look, years),
        garment,
        cloth: look.cloth % 8,
        held: match goods.wielded {
            Some(Item::Knife) => Held::Knife,
            Some(Item::Spear) => Held::Spear,
            Some(Item::Bow) => Held::Bow,
            _ => Held::Nothing,
        },
        gear,
        head_color: pick(id, 9, &[0, 1, 2, 3, 4, 5, 6, 7]),
        body: match goods.worn {
            Some(Item::Jerkin) => BodyWear::Jerkin,
            Some(Item::Coat) => BodyWear::Mail,
            _ => BodyWear::Nothing,
        },
        accessory: wear.beside.unwrap_or([Accessory::Nothing, Accessory::Nothing, Accessory::Nothing, Accessory::Pouch, Accessory::Scarf][((h >> 24) % 5) as usize]),
        mood: Mood::Neutral,
        carrying: false,
        brow: ((line >> 36) % 3) as u8,
        nose: ((line >> 32) % 4) as u8,
        eyes: ((h >> 34) % 4) as u8,
        freckles: (h >> 39).is_multiple_of(4),
        marks: Marks {
            scar: if (h >> 42).is_multiple_of(8) { 2 } else { 0 },
            ..facts.marks
        },
        shape: Shape {
            bridge: pick(root, 10, &SLIDER),
            lips: pick(root, 11, &SLIDER),
            chin: pick(root, 12, &SLIDER),
            eye_tilt: pick(id, 13, &SLIDER),
            ears: pick(id, 14, &SLIDER),
        },
        family: facts.family.map_or(0, |root| root.0 + 1),
        wrinkles: if years >= 60 {
            2
        } else if years >= 40 {
            1
        } else {
            0
        },
        trim,
        pattern,
        facial: if adult && !woman { facial_of(id, years) } else { FacialHair::None },
        outfit: wear.over,
        barefoot: poor,
        bearing: if adult { bearing_of(facts.trade, means) } else { Bearing::Plain },
    }
}

/// The mean worth of the people of a household, the person among them; their own for the player.
fn estate_of(g: &crate::game::Game, who: PersonId) -> u32 {
    let own = |id: PersonId| g.soc.goods.get(id.index()).map_or(0, worth);
    if who == g.player {
        return own(who);
    }
    let home = g.sim.world().person(who).home;
    let (mut sum, mut n) = (0, 0);
    for p in g.sim.world().people.iter().filter(|p| p.home == home) {
        sum += u64::from(own(p.id));
        n += 1;
    }
    u32::try_from(sum / n.max(1)).unwrap_or(u32::MAX)
}

/// The first of a person's kin of one kind.
fn first_kin(w: &world::World, who: PersonId, kind: Kin) -> Option<PersonId> {
    w.bio(who).and_then(|b| b.kin.iter().filter(|(_, k)| *k == kind).map(|(q, _)| *q).min())
}

/// Up through the parents, the first of each pair, then the first of the brothers and sisters.
fn root_of(w: &world::World, who: PersonId) -> PersonId {
    let mut root = who;
    // A town has no more than a few generations; the bound guards against a circle in the record.
    for _ in 0..4 {
        match first_kin(w, root, Kin::Parent) {
            Some(parent) => root = parent,
            None => break,
        }
    }
    first_kin(w, root, Kin::Sibling).map_or(root, |s| s.min(root))
}

/// Whom a person's face comes from; None for one without kin by blood. The record counts the family of a husband or a
/// wife as kin too, so of a couple with one root the second is the one who married in, with a face of their own.
fn family_of(w: &world::World, who: PersonId) -> Option<PersonId> {
    let root = root_of(w, who);
    if first_kin(w, who, Kin::Spouse).is_some_and(|s| s < who && root_of(w, s) == root) {
        return Some(who);
    }
    let kin = [Kin::Child, Kin::Sibling].iter().any(|&k| first_kin(w, who, k).is_some());
    (root != who || kin).then_some(root)
}

/// What the hands and the face of a trade are dusted with at work.
fn dirt_of(trade: &str) -> Option<Dirt> {
    Some(match trade {
        "smith" => Dirt::Soot,
        "cook" | "baker" => Dirt::Flour,
        "potter" => Dirt::Clay,
        "carpenter" | "cooper" => Dirt::Sawdust,
        "clerk" => Dirt::Ink,
        "farmer" => Dirt::Soil,
        _ => return None,
    })
}

/// 0 below the first bound, then 2, and 3 from the second.
fn level(value: u8, [plain, strong]: [u8; 2]) -> u8 {
    match value {
        v if v >= strong => 3,
        v if v >= plain => 2,
        _ => 0,
    }
}

/// What a wound or a scar is to the eye. A wound of the face made by a blade is on the jaw, any other on the cheek.
fn seen(kind: wounds::Kind, part: wounds::Part, right: bool, depth: u8, healing: Healing) -> Hurt {
    Hurt {
        kind: match kind {
            wounds::Kind::Bruise => HurtKind::Bruise,
            wounds::Kind::Cut => HurtKind::Cut,
            wounds::Kind::Gore => HurtKind::Gore,
        },
        part: match part {
            wounds::Part::Head => HurtPart::Brow,
            wounds::Part::Face if kind == wounds::Kind::Cut => HurtPart::Jaw,
            wounds::Part::Face => HurtPart::Cheek,
            wounds::Part::Arm => HurtPart::Arm,
            wounds::Part::Body => HurtPart::Body,
            wounds::Part::Leg => HurtPart::Leg,
        },
        right,
        depth,
        healing,
    }
}

/// The hurts to be drawn: the open wounds, the deepest first, then the scars.
fn hurts_of(w: &wounds::Wounds) -> [Hurt; 3] {
    let mut open: Vec<_> = w.open.iter().collect();
    open.sort_by_key(|o| std::cmp::Reverse(o.depth));
    let open = open.into_iter().map(|o| {
        let healing = match o.stage() {
            wounds::Stage::Fresh => Healing::Fresh,
            wounds::Stage::Dressed => Healing::Dressed,
            wounds::Stage::Scab => Healing::Scab,
            wounds::Stage::Fading => Healing::Fading,
        };
        seen(o.kind, o.part, o.right, o.depth, healing)
    });
    let scars = w.scars.iter().map(|s| seen(s.kind, s.part, s.right, 3, Healing::Scar));
    let mut all = [Hurt::default(); 3];
    for (slot, hurt) in all.iter_mut().zip(open.chain(scars)) {
        *slot = hurt;
    }
    all
}

/// The face a person makes now: the pain of a deep wound before it is dressed, then their strongest feeling, then
/// weariness, and else what the tension in them shows.
fn mood(g: &crate::game::Game, who: PersonId, tension: world::Tension) -> Mood {
    use overmind::affect::Expression;
    if g.soc.wounds[who.index()].open.iter().any(|w| w.depth >= 2 && w.stage() == wounds::Stage::Fresh) {
        return Mood::Pain;
    }
    match g.soc.affect_of(who, tension).map(|a| a.expression()) {
        Some(Expression::Afraid) => Mood::Fear,
        Some(Expression::Sad) => Mood::Sad,
        Some(Expression::Ashamed) => Mood::Ashamed,
        Some(Expression::Angry) => Mood::Frown,
        Some(Expression::Glad) => Mood::Smile,
        _ => match super::mood_of(tension.expression()) {
            Mood::Neutral if g.life.kept_needs().is_some_and(|n| n.rest(who) >= WEARY) => Mood::Tired,
            other => other,
        },
    }
}

/// Tiredness that shows on a face at rest: past a day of sixteen hours awake.
const WEARY: u8 = 75;

/// What a person's state shows on them now: their health, hunger, tiredness and cold, the weather they stand in and the
/// dirt of the work they are at. Only read; each level holds for hours, so a picture is seldom drawn again for it.
fn marks_of(g: &crate::game::Game, who: PersonId) -> Marks {
    let spent = 100 - g.soc.health[who.index()].min(100);
    let (tired, cold) = g.life.kept_needs().map_or((0, 0), |n| (n.rest(who), n.cold(who)));
    let hunger = g.life.living().map_or(0, |l| l.hunger(who));
    let (outside, trade) = if who == g.player {
        (!g.indoors(), None)
    } else {
        let body = &g.sim.bodies()[who.index()];
        let trade = (body.activity == world::Activity::Work).then(|| g.sim.world().person(who).trade.as_str());
        (body.inside().is_none(), trade)
    };
    let sky = g.sim.weather();
    let dirt = trade.and_then(dirt_of);
    Marks {
        scar: 0,
        // The dressings and bruises of a real wound are drawn where it sits, by `hurts`.
        bandage: 0,
        bruise: 0,
        hurts: hurts_of(&g.soc.wounds[who.index()]),
        pallor: level(spent, [51, 71]),
        rings: level(tired, [75, 90]),
        hollow: level(hunger, [60, 80]),
        flush: level(cold, [40, 70]).max(if outside && sky == sim::weather::Weather::Snow { 2 } else { 0 }),
        wet: if outside && sky == sim::weather::Weather::Rain { 2 } else { 0 },
        dirt: if dirt.is_some() { 2 } else { 0 },
        dirt_kind: dirt.unwrap_or_default(),
    }
}

/// What the game's record knows of a person now.
pub(super) fn facts_of(g: &crate::game::Game, who: PersonId) -> Facts<'_> {
    let (estate, marks) = (estate_of(g, who), marks_of(g, who));
    if who == g.player {
        return Facts { estate, marks, sex: Sex::Man, ..Facts::default() };
    }
    let w = g.sim.world();
    let p = w.person(who);
    let wed = first_kin(w, who, Kin::Spouse).is_some();
    Facts { trade: &p.trade, estate, marks, family: family_of(w, who), sex: p.sex, wed }
}

/// The description of a person of the game, the player included: their record, and the expression their feelings show
/// now (the player's own tension for the player).
pub(crate) fn of(g: &crate::game::Game, who: PersonId) -> Person {
    let goods = g.soc.goods[who.index()];
    let facts = facts_of(g, who);
    if who == g.player {
        Person { mood: mood(g, who, g.player_tension), ..person_with(who, g.look, PLAYER_AGE, &goods, &facts) }
    } else {
        let p = g.sim.world().person(who);
        Person { mood: mood(g, who, g.sim.tension(who)), ..person_with(who, p.look, p.age, &goods, &facts) }
    }
}

#[cfg(test)]
#[path = "signature_tests.rs"]
mod tests;
#[cfg(test)]
#[path = "wounds_tests.rs"]
mod wounds_tests;
