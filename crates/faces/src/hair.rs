//! The hair and the beard of a person of the game, as the engine wears them. The game names a cut and a beard; the
//! engine has several of each family, and every person wears theirs in their own way. All that differs follows from
//! the person's seed, so the same person always has the same head; what a family shares follows from the family.

use crate::person::pick;
use art::people::{self, Age, FacialHair};
use procedural_characters::figure::person as fp;

/// What each draw below is for: a seed gives another number for every one of them.
mod salt {
    pub const CUT: u64 = 31;
    pub const LONG: u64 = 32;
    pub const SIDES: u64 = 33;
    pub const BACK: u64 = 34;
    pub const SIDE: u64 = 35;
    pub const MESSY: u64 = 36;
    pub const LIFT: u64 = 37;
    pub const TAIL: u64 = 38;
    pub const TIED: u64 = 39;
    pub const BROW: u64 = 40;
    pub const PEAK: u64 = 41;
    pub const TEMPLES: u64 = 42;
    pub const LINE: u64 = 43;
    pub const PRONE: u64 = 44;
    pub const BALD: u64 = 45;
    pub const WAVY: u64 = 46;
    pub const LOCK: u64 = 47;
    pub const THICK: u64 = 48;
    pub const NEXT: u64 = 49;
    pub const TOWARD: u64 = 30;
    pub const BEARD: u64 = 50;
    pub const GROWN: u64 = 51;
    pub const SHADE: u64 = 52;
    pub const WIDE: u64 = 53;
    pub const LIP: u64 = 54;
    pub const NEXT_BEARD: u64 = 55;
    pub const TOWARD_BEARD: u64 = 56;
    pub const GREY_BEARD: u64 = 57;
    pub const ARCH: u64 = 60;
    pub const SLANT: u64 = 61;
    pub const APART: u64 = 62;
    pub const BUSHY: u64 = 63;
    pub const LONG_BROW: u64 = 64;
    pub const BROW_THICK: u64 = 65;
    pub const SHEEN: u64 = 66;
    pub const TIPS: u64 = 67;
    pub const SALT: u64 = 68;
}

/// A share from 0 to 1 that is the seed's own for a use.
fn share(seed: u64, salt: u64) -> f64 {
    const STEPS: [f64; 17] = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0];
    pick(seed, salt, &STEPS) / 16.0
}

/// How far, at the most, a person's hair or beard lies from its own row of the engine's table toward another of the
/// same family: under half, so that it stays nearer its own.
const TOWARD: f64 = 0.45;

/// A measure between two bounds, as the seed has it for a use.
fn between(seed: u64, salt: u64, [least, most]: [f64; 2]) -> f64 {
    least + (most - least) * share(seed, salt)
}

fn within(value: f64, [least, most]: [f64; 2]) -> f64 {
    value.clamp(least, most)
}

/// The cuts of the engine that pass for the one the game names; the first is the plain one. The engine has cuts that no
/// family here holds (a strip over a shaven head, spikes, a level top): they are not of this town.
fn cuts_of(who: &people::Person) -> &'static [fp::Cut] {
    use fp::Cut as F;
    use people::Cut as C;
    match (who.cut, who.woman) {
        (C::Buzz, _) => &[F::Buzz, F::BrushCut, F::FadedCrop, F::LowFade, F::SkinFade],
        (C::Crop, _) => &[F::Crop, F::ShortFringe, F::ForwardCrop, F::TaperedPart, F::Curtains, F::Cowlick, F::WidowsPeak, F::RatTail, F::MidFade, F::RaggedCrop, F::BandCrop],
        (C::SidePart, _) => &[F::SidePart, F::TaperedPart, F::SideSweep, F::SlickBack, F::Quiff, F::Taper, F::Pompadour, F::FadedSidePart],
        (C::Tousled, _) => &[F::Pixie, F::Tousled, F::SweptPixie, F::Wispy, F::StubTail],
        (C::CloseCurls, _) => &[F::CloseCurls, F::TaperedCurls, F::RoundCurls, F::FadedCurls, F::RowBraids],
        (C::Curls, _) => &[F::Curls, F::CurlyBob, F::ShortWaves, F::RoundCurls, F::BigRoundCurls, F::Twists],
        (C::Bowl, _) => &[F::Bowl, F::HighBowl, F::MopTop, F::Pageboy],
        (C::ShavedSides, _) => &[F::Undercut, F::UndercutSwept, F::HighAndTight, F::TopKnot, F::HighFade],
        (C::Long, true) => &[F::Long, F::LongSidePart, F::LongLayers, F::VeryLong, F::LongFringe, F::LongSwept, F::TemplePlaits, F::Locks, F::BandLong],
        (C::Long, false) => &[F::Long, F::LongSidePart, F::LongSweptBack, F::LongLayers, F::Wild, F::Unkempt, F::Mullet, F::TemplePlaits, F::Locks, F::BandLong],
        (C::Waves, _) => &[F::Waves, F::DeepWaves, F::WavyBob, F::Mane, F::TemplePlaitsWaves, F::TemplePlaitsMane, F::BandWaves],
        (C::Ringlets, _) => &[F::Ringlets, F::LongCurls, F::CurledEnds, F::LooseRinglets, F::FringeRinglets, F::ShoulderRinglets],
        (C::CentrePart, _) => &[F::CentrePart, F::LongCurtains, F::LongBob, F::ShoulderFringe, F::Shag, F::SweptBack],
        (C::HalfUp, _) => &[F::HalfUp, F::HalfBun, F::HalfUpWaves, F::HalfUpFringe, F::HalfUpCurls, F::LocksHalfUp],
        (C::Bob, _) => &[F::Bob, F::BluntBob, F::FlickBob, F::AngledBob, F::FringeBob, F::TemplePlaitsShort, F::ShoulderLocks, F::BandBob],
        (C::Ponytail, true) => &[F::Ponytail, F::LowTail, F::SideTail, F::FringeTail, F::LongTail, F::RowBraidsTail, F::BoundTail, F::LongBoundTail],
        (C::Ponytail, false) => &[F::Ponytail, F::LowTail, F::Queue, F::ShavenTail, F::RowBraidsTail, F::BoundTail, F::ShavenBoundTail],
        (C::HighTail, _) => &[F::HighTail, F::TopTail, F::TwinTails, F::HighTwinTails, F::TendrilTail],
        (C::Braid, true) => &[F::Braid, F::LongBraid, F::SideBraid, F::HighBraid, F::FringeBraid, F::SmallBraids, F::TendrilBraid],
        (C::Braid, false) => &[F::Braid, F::HighBraid, F::ShavenBraid, F::ShortPlait, F::SmallBraids],
        (C::TwinBraids, _) => &[F::TwinBraids, F::ShortTwinBraids, F::LongTwinBraids, F::FringeTwinBraids, F::LowTwinBraids, F::Loops, F::LongLoops, F::FringeLoops],
        (C::Crown, _) => &[F::Crown, F::CrownAndLong, F::CrownAndFringe, F::CrownAndWaves, F::TendrilCrown],
        (C::LowBun, _) => &[F::LowBun, F::MidBun, F::EarBuns, F::FringeLowBun, F::LooseLowBun, F::TendrilLowBun, F::SideKnot, F::SideKnotAndEnd],
        (C::Bun, _) => &[F::Bun, F::BigBun, F::TwinBuns, F::FringeBun, F::SmallBun, F::MessyBun, F::RowBraidsBun, F::TendrilBun],
        (C::Receding, _) => &[F::Receding, F::CombOver, F::RecedingCrop, F::ThinOnTop, F::RecedingSwept],
        (C::Tonsure, _) => &[F::Tonsure, F::SmallTonsure, F::Wreath, F::LongWreath],
        (C::Forelock, _) => &[F::Forelock, F::ScalpLock, F::ForelockAndStubble],
        (C::Shaved, _) => &[F::Shaved, F::Stubbled, F::ShavenShadow, F::ShavenReceded],
    }
}

/// The beards of the engine that pass for the one the game names; the first is the plain one.
fn beards_of(facial: FacialHair) -> &'static [fp::Beard] {
    use fp::Beard as B;
    use FacialHair as F;
    match facial {
        F::None => &[B::None],
        F::Stubble => &[B::Stubble, B::Shadow, B::HeavyStubble, B::MoustacheAndStubble, B::StubbleAndPatch, B::ChevronAndStubble],
        F::Beard => &[B::Full, B::RoundBeard, B::ShortBoxed, B::Spade, B::SquareBeard, B::Ducktail, B::Forked, B::ShortFull, B::BushyFull, B::CurlyBeard, B::ShortCurly],
        F::Moustache => &[B::Moustache, B::Walrus, B::Handlebar, B::Pencil, B::WideMoustache, B::BushyMoustache, B::Chevron, B::WaxedPoints],
        F::LongMoustache => &[B::LongMoustache, B::Horseshoe, B::HangingMoustache, B::LongMoustacheAndPatch, B::LongMoustacheAndStubble],
        F::Sideburns => &[B::Sideburns, B::LongSideburns, B::MuttonChops, B::JoinedChops, B::SideburnsAndStubble, B::FlaredSideburns, B::FlaredAndMoustache, B::CurlyChops],
        F::Goatee => &[B::Goatee, B::ChinBeard, B::PointAndMoustache, B::CircleBeard, B::Anchor, B::WideChin, B::Stiletto, B::HandlebarAndChin, B::SoulPatch, B::PointsAndChin],
        F::Trimmed => &[B::Trimmed, B::ShortBoxed, B::ChinStrap, B::ChinCurtain, B::NeckBeard, B::JawLine],
        F::LongBeard => &[B::Long, B::LongForked, B::Hermit, B::LongPointed, B::LongAndWide, B::Patriarch, B::LongCurly],
        F::BraidedBeard => &[B::Braided, B::TwinBraided, B::ShortBraided, B::BraidedAndMoustache],
    }
}

/// How the person wears their hair. `line` is the family's number, or the person's own where they have none.
pub(crate) fn hair_of(who: &people::Person, seed: u64, line: u64) -> fp::Hairdo {
    // (a name the engine has no measures for yet is passed over)
    let known: Vec<fp::Hairdo> = cuts_of(who).iter().map(|cut| cut.hairdo()).filter(|hair| *hair != fp::Hairdo::PLAIN).collect();
    // nobody's hair is quite a row of the table: it lies some way toward another of its kind
    let mut hair = match known.is_empty() {
        true => fp::Hairdo::PLAIN,
        false => pick(seed, salt::CUT, &known).toward(&pick(seed, salt::NEXT, &known), between(seed, salt::TOWARD, [0.0, TOWARD])),
    };
    // a little longer or shorter than the next one's, and not the same all round
    let long = between(seed, salt::LONG, [0.9, 1.12]);
    hair.top = within(hair.top * long, fp::Hairdo::LENGTH);
    hair.sides = within(hair.sides * long * between(seed, salt::SIDES, [0.92, 1.08]), fp::Hairdo::LENGTH);
    hair.back = within(hair.back * long * between(seed, salt::BACK, [0.92, 1.1]), fp::Hairdo::LENGTH);
    hair.side = if share(seed, salt::SIDE) < 0.5 { 1.0 } else { -1.0 };
    hair.messy = within(hair.messy * between(seed, salt::MESSY, [0.8, 1.35]), fp::Hairdo::MESSY);
    hair.lift = within(hair.lift * between(seed, salt::LIFT, [0.85, 1.3]), fp::Hairdo::LIFT);
    hair.brow = within(hair.brow + between(seed, salt::BROW, [-0.02, 0.02]), fp::Hairdo::BROW);
    if hair.tie != fp::Tie::None {
        hair.tail = within(hair.tail * between(seed, salt::TAIL, [0.85, 1.2]), fp::Hairdo::TAIL);
        hair.tie_at = within(hair.tie_at + between(seed, salt::TIED, [-5.0, 5.0]), fp::Hairdo::TIE_AT);
    }
    // what the hair itself is like runs in the family, straighter or wavier; how broad its locks are is the person's own
    hair.wave = within(hair.wave * pick(line, salt::WAVY, &[0.6, 0.85, 1.0, 1.0, 1.25, 1.6]), fp::Hairdo::WAVE);
    hair.lock = within(hair.lock * between(seed, salt::LOCK, [0.88, 1.18]), fp::Hairdo::LOCK);
    hair.thick = within(hair.thick * between(seed, salt::THICK, [0.85, 1.2]), fp::Hairdo::THICK);
    // its paint is the person's own: how it shines, ends the sun has paled, and whether grey comes in strands
    hair.sheen = within(hair.sheen * between(seed, salt::SHEEN, [0.6, 1.5]), fp::Hairdo::SHEEN);
    hair.tips = within(hair.tips + pick(seed, salt::TIPS, &[0.0, 0.0, 0.0, 0.12, 0.24]), fp::Hairdo::TIPS);
    hair.salt = pick(seed, salt::SALT, &[0.0, 0.35, 0.6, 0.85, 1.0]);
    // it thins with the years
    let thin = ((f64::from(who.years) - 55.0) / 30.0).clamp(0.0, 1.0);
    hair.skin = within(hair.skin + 0.14 * thin, fp::Hairdo::SHARE);
    // the hairline is the family's: how high over the brow, a point in its middle, how far back at the temples
    hair.line[0] = within(hair.line[0] + pick(line, salt::LINE, &[-3.0, 0.0, 0.0, 2.0, 4.0]), fp::Hairdo::LINE);
    hair.peak = within(hair.peak + pick(line, salt::PEAK, &[0.0, 0.0, 0.0, 4.0, 7.0]), fp::Hairdo::PEAK);
    if !who.woman {
        hair.temples = within(hair.temples + pick(line, salt::TEMPLES, &[0.0, 0.0, 2.0, 4.0]), fp::Hairdo::TEMPLES);
    }
    hair
}

/// How far the person has gone bald: it runs in a family and comes to its men with the years.
pub(crate) fn balding_of(who: &people::Person, seed: u64, line: u64) -> f64 {
    if who.woman || who.age == Age::Child {
        return 0.0;
    }
    let prone = pick(line, salt::PRONE, &[0.0, 0.0, 0.0, 0.3, 0.6, 1.0]);
    let years = ((f64::from(who.years) - 28.0) / 40.0).clamp(0.0, 1.0);
    // what the game calls the cut still holds: a head it calls full of hair recedes at the temples at the most, and one
    // of the bald kinds goes no further than a bare crown with hair at the sides
    let bald_kind = matches!(who.cut, people::Cut::Receding | people::Cut::Tonsure | people::Cut::Forelock | people::Cut::Shaved);
    (prone * years * 6.0 * between(seed, salt::BALD, [0.8, 1.2])).min(if bald_kind { 5.0 } else { 2.5 })
}

/// How the person wears their beard.
pub(crate) fn whiskers_of(who: &people::Person, seed: u64) -> fp::Whiskers {
    let known: Vec<fp::Whiskers> = beards_of(who.facial).iter().map(|beard| beard.whiskers()).filter(|w| who.facial == FacialHair::None || *w != fp::Whiskers::NONE).collect();
    let mut whiskers = match known.is_empty() {
        true => fp::Whiskers::NONE,
        false => pick(seed, salt::BEARD, &known).toward(&pick(seed, salt::NEXT_BEARD, &known), between(seed, salt::TOWARD_BEARD, [0.0, TOWARD])),
    };
    let grown = between(seed, salt::GROWN, [0.85, 1.2]);
    for long in [&mut whiskers.patch, &mut whiskers.chin, &mut whiskers.jaw, &mut whiskers.cheeks, &mut whiskers.burns, &mut whiskers.neck] {
        *long = within(*long * grown, fp::Whiskers::LENGTH);
    }
    if whiskers.lip > 0.0 {
        whiskers.lip = within(whiskers.lip * between(seed, salt::LIP, [0.85, 1.25]), fp::Whiskers::LIP);
        whiskers.wide = within(whiskers.wide * between(seed, salt::WIDE, [0.9, 1.15]), fp::Whiskers::WIDE);
    }
    // a beard greys in its own time, sooner than the head more often than later
    whiskers.grey = within(whiskers.grey + between(seed, salt::GREY_BEARD, [-0.15, 0.4]), fp::Whiskers::GREY);
    // a grown man who shaves is not always freshly shaven
    if who.facial == FacialHair::None && !who.woman && who.age != Age::Child {
        whiskers.shade = pick(seed, salt::SHADE, &[0.0, 0.0, 0.0, 0.2, 0.35]);
    }
    whiskers
}

/// The person's eyebrows. Their form runs in the family; how thick and how unruly they are is the person's own, and
/// grows with a man's years.
pub(crate) fn brows_of(who: &people::Person, seed: u64, line: u64) -> fp::Brows {
    let thick = [1.0, 0.8, 1.35][usize::from(who.brow % 3)] * if who.woman { 0.85 } else { 1.0 };
    let old = if who.woman { 0.0 } else { ((f64::from(who.years) - 45.0) / 30.0).clamp(0.0, 1.0) };
    fp::Brows {
        thick: within(thick * between(seed, salt::BROW_THICK, [0.9, 1.15]), fp::Brows::THICK),
        arch: pick(line, salt::ARCH, &[0.006, 0.014, 0.018, 0.018, 0.024, 0.032]) + if who.woman { 0.004 } else { 0.0 },
        slant: pick(line, salt::SLANT, &[-0.008, -0.004, 0.0, 0.0, 0.004, 0.009]),
        long: pick(line, salt::LONG_BROW, &[0.88, 0.95, 1.0, 1.0, 1.06, 1.12]),
        // in a few families of men the brows meet
        apart: if who.woman { pick(line, salt::APART, &[0.06, 0.07, 0.07, 0.08]) } else { pick(line, salt::APART, &[0.0, 0.045, 0.06, 0.07, 0.07, 0.07, 0.08]) },
        bushy: within(if who.woman { 0.0 } else { pick(seed, salt::BUSHY, &[0.0, 0.0, 0.2, 0.45]) + 0.55 * old }, fp::Brows::BUSHY),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use art::people::Person;

    fn man(seed: u64, years: u8) -> Person {
        Person { woman: false, age: if years > 60 { Age::Old } else { Age::Adult }, years, ..Person::from_seed(seed) }
    }

    #[test]
    fn the_same_person_has_the_same_head() {
        for seed in 0..40 {
            let who = man(seed, 40);
            assert_eq!(hair_of(&who, seed, seed), hair_of(&who, seed, seed));
            assert_eq!(whiskers_of(&who, seed), whiskers_of(&who, seed));
        }
    }

    #[test]
    fn people_of_one_cut_do_not_all_wear_it_alike() {
        let heads: Vec<fp::Hairdo> = (0..40).map(|seed| hair_of(&Person { cut: people::Cut::Long, ..man(seed, 30) }, seed, seed)).collect();
        let first = heads[0];
        assert!(heads.iter().any(|hair| *hair != first));
        // and every one of them is long hair still
        assert!(heads.iter().all(|hair| hair.back > 0.8), "{heads:?}");
    }

    const CUTS: [people::Cut; 25] = {
        use people::Cut::*;
        [
            Buzz, Crop, SidePart, Tousled, CloseCurls, Curls, Bowl, ShavedSides, Long, Waves, Ringlets, CentrePart, HalfUp, Bob, Ponytail, HighTail,
            Braid, TwinBraids, Crown, LowBun, Bun, Receding, Tonsure, Forelock, Shaved,
        ]
    };
    const BEARDS: [FacialHair; 10] = {
        use FacialHair::*;
        [None, Stubble, Beard, Moustache, LongMoustache, Sideburns, Goatee, Trimmed, LongBeard, BraidedBeard]
    };

    #[test]
    fn every_measure_stays_in_its_range() {
        let inside = |value: f64, [least, most]: [f64; 2], what: &str| assert!((least..=most).contains(&value), "{what}: {value} of {least}..{most}");
        for (n, cut) in CUTS.iter().enumerate() {
            for woman in [false, true] {
                for turn in 0..12u64 {
                    let seed = turn * 31 + n as u64;
                    let facial = BEARDS[(seed % 10) as usize];
                    let who = Person { cut: *cut, woman, facial, ..man(seed, 20 + (seed % 60) as u8) };
                    let (what, line) = (format!("{cut:?} {facial:?} {seed}"), seed / 3);
                    let hair = hair_of(&who, seed, line);
                    {
                        use fp::Hairdo as H;
                        let measures = [
                            (hair.top, H::LENGTH), (hair.sides, H::LENGTH), (hair.back, H::LENGTH), (hair.lift, H::LIFT), (hair.messy, H::MESSY),
                            (hair.brow, H::BROW), (hair.peak, H::PEAK), (hair.temples, H::TEMPLES), (hair.line[0], H::LINE), (hair.tie_at, H::TIE_AT),
                            (hair.tail, H::TAIL), (hair.wave, H::WAVE), (hair.lock, H::LOCK), (hair.thick, H::THICK), (hair.skin, H::SHARE),
                            (hair.sheen, H::SHEEN), (hair.tips, H::TIPS), (hair.salt, H::SHARE), (hair.fade, H::FADE),
                        ];
                        measures.into_iter().for_each(|(value, range)| inside(value, range, &what));
                    }
                    inside(balding_of(&who, seed, line), [0.0, 5.0], &what);
                    let w = whiskers_of(&who, seed);
                    {
                        use fp::Whiskers as W;
                        let measures = [
                            (w.lip, W::LIP), (w.wide, W::WIDE), (w.droop, W::DROOP), (w.patch, W::LENGTH), (w.chin, W::LENGTH), (w.jaw, W::LENGTH),
                            (w.cheeks, W::LENGTH), (w.burns, W::LENGTH), (w.neck, W::LENGTH), (w.high, W::HIGH), (w.join, W::SHARE), (w.shade, W::SHARE),
                            (w.grey, W::GREY),
                        ];
                        measures.into_iter().for_each(|(value, range)| inside(value, range, &what));
                    }
                    // one who wears a beard has one, of whatever kind
                    assert!(facial == FacialHair::None || w.grown() || w.lip > 0.0 || w.shade > 0.0, "{what}: {w:?}");
                    let brows = brows_of(&who, seed, line);
                    {
                        use fp::Brows as B;
                        let measures = [(brows.thick, B::THICK), (brows.arch, B::ARCH), (brows.slant, B::SLANT), (brows.long, B::LONG), (brows.apart, B::APART), (brows.bushy, B::BUSHY)];
                        measures.into_iter().for_each(|(value, range)| inside(value, range, &what));
                    }
                }
            }
        }
    }

    /// The game's words for a stranger name the kind of hair; every row of a family is of that kind.
    #[test]
    fn every_row_of_a_family_is_of_the_kind_the_game_names() {
        use people::Cut as C;
        // every row of a family, and each as far toward every other of the family as a person's hair may lie
        let rows = |cut: C, woman: bool| -> Vec<(fp::Cut, fp::Hairdo)> {
            let family: Vec<(fp::Cut, fp::Hairdo)> = cuts_of(&Person { cut, woman, ..man(1, 30) }).iter().map(|row| (*row, row.hairdo())).collect();
            let ways = family.iter().flat_map(|(row, own)| family.iter().filter(move |(other, _)| other != row).map(move |(_, other)| (*row, own.toward(other, TOWARD))));
            family.iter().copied().chain(ways).collect()
        };
        for woman in [false, true] {
            // long hair: on the head, or in what hangs from where it is tied
            for cut in [C::Long, C::Waves, C::Ringlets, C::CentrePart, C::HalfUp, C::Ponytail, C::HighTail, C::Braid, C::TwinBraids] {
                for (row, hair) in rows(cut, woman) {
                    let hangs = hair.tie != fp::Tie::None && hair.tail >= 0.5;
                    assert!(hair.long() >= 0.8 || hangs, "{cut:?} {row:?}");
                    assert!(hair.gone < 3.0, "{cut:?} {row:?}");
                }
            }
            for cut in [C::Buzz, C::Crop, C::SidePart, C::Tousled, C::CloseCurls, C::Curls, C::Bowl, C::ShavedSides] {
                for (row, hair) in rows(cut, woman) {
                    assert!(hair.long() <= 0.9 && hair.gone < 3.0, "{cut:?} {row:?}");
                }
            }
            // a head that goes bald shows it: the hair is gone, or the crown is shaven
            for cut in [C::Receding, C::Tonsure] {
                for (row, hair) in rows(cut, woman) {
                    assert!(hair.gone >= 3.0 || hair.shave == fp::Shave::Crown, "{cut:?} {row:?}");
                }
            }
            for cut in [C::Forelock, C::Shaved] {
                for (row, hair) in rows(cut, woman) {
                    assert!(hair.long() <= 0.1, "{cut:?} {row:?}");
                }
            }
        }
        // and every family is a family: its rows differ
        for cut in CUTS {
            for woman in [false, true] {
                let family: Vec<(fp::Cut, fp::Hairdo)> = cuts_of(&Person { cut, woman, ..man(1, 30) }).iter().map(|row| (*row, row.hairdo())).collect();
                for (n, (row, hair)) in family.iter().enumerate() {
                    assert!(family[..n].iter().all(|(_, other)| other != hair), "{cut:?} {row:?}");
                }
            }
        }
    }

    #[test]
    fn baldness_comes_to_men_with_the_years_and_runs_in_the_family() {
        use people::Cut as C;
        let bald = |cut: C, years: u8, line: u64| (0..30).map(|seed| balding_of(&Person { cut, ..man(seed, years) }, seed, line)).fold(0.0, f64::max);
        let lines: Vec<u64> = (0..60).collect();
        assert!(lines.iter().all(|line| bald(C::Receding, 25, *line) == 0.0), "nobody is bald at 25");
        assert!(lines.iter().any(|line| bald(C::Receding, 65, *line) >= 3.0), "some families are bald at 65");
        assert!(lines.iter().any(|line| bald(C::Receding, 65, *line) == 0.0), "some families never are");
        // a man the game calls long-haired keeps the hair of his crown at any age
        assert!(lines.iter().all(|line| bald(C::Long, 80, *line) <= 2.5));
        assert!(lines.iter().any(|line| bald(C::Long, 80, *line) > 0.0));
        let woman = Person { woman: true, ..man(3, 70) };
        assert!(lines.iter().all(|line| balding_of(&woman, 3, *line) == 0.0));
    }

    #[test]
    fn waviness_runs_in_the_family_and_hair_thins_with_the_years() {
        let waves = |seed: u64, line: u64, years: u8| hair_of(&Person { cut: people::Cut::Waves, ..man(seed, years) }, seed, line);
        // one person in forty families: the same row of the cut, waved as each family's hair is
        let of_lines: Vec<f64> = (0..40).map(|line| waves(7, line, 30).wave).collect();
        assert!(of_lines.iter().any(|wave| *wave != of_lines[0]), "{of_lines:?}");
        assert_eq!(waves(7, 3, 30).wave, waves(7, 3, 31).wave);
        for seed in 0..20 {
            assert!(waves(seed, 3, 80).skin > waves(seed, 3, 30).skin, "{seed}");
        }
    }

    #[test]
    fn a_shaven_face_stays_without_a_beard() {
        for seed in 0..60 {
            let who = Person { facial: FacialHair::None, ..man(seed, 35) };
            let whiskers = whiskers_of(&who, seed);
            assert!(!whiskers.grown() && whiskers.lip == 0.0, "{seed}: {whiskers:?}");
        }
    }
}
