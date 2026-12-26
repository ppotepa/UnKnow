//! A person's own way of talking (packet OD, switch `idiolect`).
//!
//! From the world seed and the person (traits, trade, age) a stable profile: which word for yes and for
//! no, which way to thank and to take leave, which filler before a statement, whether to hedge as "I
//! believe". Nothing here chooses what is said: the message is the same, the composer words it from the
//! profile (`lingua::english::constructions::Idiom`), and the reader reads every wording back. The
//! profile never uses the line's number or the clock, so a resident words the same message the same way
//! each time; only a change of mood (a short, sharp speaker) changes it, and then back when it passes.

use crate::reply::Mood;
use kernel::{draw_below, stream, PersonId};
use lingua::voice::{Idiom, IDIOM_SIZES};
use lingua::marks::Register;
use world::Person;

pub(crate) mod budget;

const SALT: u64 = 0x1D10_1EC7;

/// How much a person says.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Talk {
    Terse,
    Plain,
    Talkative,
}

/// How talkative a person is: the sociability and warmth of the temperament.
pub fn talk_of(p: &Person) -> Talk {
    let soc = u32::from(p.temperament.sociability.0) * 100 / 65_535;
    let warm = u32::from(p.temperament.warmth.0) * 100 / 65_535;
    if soc < 35 && warm < 55 {
        Talk::Terse
    } else if soc >= 62 {
        Talk::Talkative
    } else {
        Talk::Plain
    }
}

/// How warm a person is to one listener.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Warmth {
    Cold,
    Even,
    Warm,
}

/// What of a person's character is heard in talk with one listener.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Bearing {
    pub talk: Talk,
    pub warmth: Warmth,
    /// Says why, with a refusal.
    pub explains: bool,
    /// Calls the listener by name.
    pub names: bool,
    /// Asks after the listener.
    pub asks: bool,
    /// The per cent chance of adding something unasked.
    pub adds: u8,
}

impl Bearing {
    pub const EVEN: Bearing = Bearing { talk: Talk::Plain, warmth: Warmth::Even, explains: false, names: false, asks: false, adds: 0 };
}

pub fn bearing(p: &Person, liking: i8, familiarity: u8) -> Bearing {
    let pct = |u: u16| u32::from(u) * 100 / 65_535;
    let warm = pct(p.temperament.warmth.0);
    let c = p.character;
    let talk = talk_of(p);
    let warmth = if liking >= 40 {
        Warmth::Warm
    } else if liking <= -20 || warm < 35 || c.suspicion >= 65 {
        Warmth::Cold
    } else if warm >= 65 {
        Warmth::Warm
    } else {
        Warmth::Even
    };
    // the terse and the cold add nothing; the rest add to about one answer in two or three
    let adds = match talk {
        _ if warmth == Warmth::Cold => 0,
        Talk::Terse => 0,
        Talk::Plain => 40,
        Talk::Talkative => 50,
    };
    Bearing {
        talk,
        warmth,
        adds,
        explains: warmth != Warmth::Cold && c.patience >= 50,
        names: warmth == Warmth::Warm || (warmth == Warmth::Even && (liking >= 10 || familiarity >= 40)),
        asks: talk != Talk::Terse && warmth != Warmth::Cold && (c.curiosity >= 45 || warmth == Warmth::Warm),
    }
}

pub fn bearing_toward(me: PersonId, asker: PersonId, g: &crate::speech::Ground) -> Bearing {
    let r = g.soc.minds.relation(me, asker);
    g.sim.world().people.get(me.index()).map_or(Bearing::EVEN, |p| bearing(p, r.liking, r.familiarity))
}

/// The register a bearing gives to what would be said in `base`; a curt line stays curt.
pub fn in_register(base: Register, b: Bearing) -> Register {
    match (b.warmth, b.talk, base) {
        (_, _, Register::Curt) => Register::Curt,
        (Warmth::Cold, Talk::Terse, _) => Register::Curt,
        (Warmth::Cold, _, _) => Register::Plain,
        (Warmth::Warm, Talk::Talkative, _) => Register::Warm,
        (Warmth::Warm, _, Register::Plain) => Register::Warm,
        (_, _, r) => r,
    }
}

/// The stable profile of a person: no mood in it.
pub fn profile(seed: u64, who: PersonId, p: &Person) -> Idiom {
    let roll = |k: u64, n: u64| draw_below(seed, stream::TALK, u64::from(who.0), SALT ^ k, 0, n as u32) as u8;
    let chance = |k: u64, per_cent: u32| draw_below(seed, stream::TALK, u64::from(who.0), SALT ^ (k + 0x100), 0, 100) < per_cent;
    let n = |i: usize| u64::from(IDIOM_SIZES[i]);
    let mut i = Idiom { opener: 1 + roll(10, n(0) - 1), yes: roll(11, n(1)), no: roll(12, n(2)), thanks: roll(13, n(3)), farewell: roll(14, n(4)), hedge: 0, formal: false };
    let old = p.age >= 55;
    let young = p.age <= 25;
    // Formality, a mark of its own: rare, likelier in the old, in an office and in the disciplined.
    let office = matches!(p.trade.as_str(), "clerk" | "warden" | "acolyte");
    let disciplined = u32::from(p.temperament.discipline.0) * 100 / 65_535 >= 70;
    let percent: u32 = 3 + if old { 12 } else { 0 } + if office { 25 } else { 0 } + if disciplined { 5 } else { 0 };
    i.formal = chance(20, if young { percent / 3 } else { percent });
    // The trade lends its turns of phrase.
    match p.trade.as_str() {
        "farmer" => {
            i.thanks = 3;
            if chance(1, 50) {
                i.yes = 3;
            }
        }
        "smith" => {
            i.opener = 2;
            if chance(2, 60) {
                i.no = 1;
            }
        }
        "carpenter" => i.thanks = 2,
        "cook" | "host" => {
            i.farewell = 2;
            if chance(3, 50) {
                i.thanks = 4;
            }
        }
        "keeper" | "clerk" => {
            i.thanks = 4;
            i.farewell = 4;
        }
        "warden" | "forester" => i.farewell = 5,
        _ => {}
    }
    // Age: the old are formal and old-fashioned, the young brisk.
    if old {
        if chance(4, 55) {
            i.farewell = 3;
        }
        if chance(5, 55) {
            i.thanks = 3;
        }
        if chance(6, 45) {
            i.yes = 3;
        }
        if chance(7, 50) {
            i.opener = 1;
        }
    } else if young {
        if chance(8, 55) {
            i.farewell = 1;
        }
        if chance(9, 55) {
            i.thanks = 2;
        }
        if chance(10, 50) {
            i.yes = 1;
        }
        if chance(11, 50) {
            i.no = 1;
        }
    }
    // Hedging: the patient and the careful say "I believe".
    let c = p.character;
    i.hedge = u8::from(c.patience >= 60 || c.risk <= 40);
    // How much it says: the terse keep to the shortest words and no filler; the talkative fill every statement.
    match talk_of(p) {
        Talk::Terse => {
            i.opener = 0;
            i.thanks = 1;
            i.farewell = 1;
            i.yes = 0;
            i.no = 0;
        }
        Talk::Plain => {
            if !chance(12, 45) {
                i.opener = 0;
            }
        }
        Talk::Talkative => {}
    }
    i
}

/// Whether the turn keyed `turn` opens with the speaker's hesitation. It is a trait of the nervous, not a habit of speech:
/// the chance, in percent, is the speaker's anxiety (0 to 100) weighted by their neuroticism, so that a calm speaker never
/// hesitates and the host's turn has one about once in five. The key is any number that tells the turns of one speaker apart.
pub fn hesitates(seed: u64, turn: u64, who: PersonId, p: &Person, anxiety: u8) -> bool {
    let neuroticism = u32::from(p.temperament.neuroticism.0) * 100 / 65_535;
    let per_cent = u32::from(anxiety) * neuroticism / HESITATION_SCALE;
    draw_below(seed, stream::TALK, u64::from(who.0), SALT ^ 0x0FE2, turn, 100) < per_cent
}

/// The hesitation of the turn keyed `turn`: the speaker's own filler (`profile`) when the draw says so, else none. A mood
/// that shortens speech takes the filler away (`in_mood`).
pub fn hesitation(seed: u64, turn: u64, who: PersonId, p: &Person, mood: &Mood) -> Idiom {
    let filler = in_mood(profile(seed, who, p), mood).opener;
    Idiom { opener: if hesitates(seed, turn, who, p, mood.anxiety) { filler } else { 0 }, ..Idiom::default() }
}

/// Anxiety times neuroticism (each in percent) over this is the chance in percent of a hesitation: the host's 19 and 57
/// give one turn in five.
const HESITATION_SCALE: u32 = 50;

/// The same person toward one other: the register the relation gives (`reply::register_for`, a plan's own register) leaves a
/// courteous or familiar speaker as the profile is, and a curt one, who owes this listener nothing, drops the filler and the
/// long thanks and farewells. Yes and no, and the hedge, are the speaker's own and stay.
pub fn toward(base: Idiom, register: Register) -> Idiom {
    match register {
        Register::Curt => Idiom { opener: 0, thanks: base.thanks.min(1), farewell: base.farewell.min(1), ..base },
        Register::Plain | Register::Warm | Register::Polite => base,
    }
}

/// The same person in a mood: a short, sharp or low speaker drops the fillers and the courtesies; calm gives the profile as
/// it is. Which word the person says for yes and for no, and the hedge, are the voice and stay in every mood: they are as
/// short as the plain words.
pub fn in_mood(base: Idiom, mood: &Mood) -> Idiom {
    if mood.manner(lingua::marks::Register::Plain).brevity == 0 {
        return base;
    }
    Idiom { opener: 0, thanks: base.thanks.min(1), farewell: base.farewell.min(1), ..base }
}

/// The style of one person toward one other in one mood: the stable profile, then the directed relation, then the mood.
pub fn style(profile: Idiom, register: Register, mood: &Mood) -> Idiom {
    in_mood(toward(profile, register), mood)
}

/// What no relation and no mood changes in a person's idiom: the word for yes, the word for no, and the hedge.
pub fn voice(i: &Idiom) -> (u8, u8, u8) {
    (i.yes, i.no, i.hedge)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn about_one_in_ten_is_formal_and_no_register_or_mood_changes_it() {
        let (mut formal, mut all) = (0usize, 0usize);
        for seed in 1..=12 {
            for (k, p) in folk(seed).iter().enumerate() {
                let i = profile(seed, PersonId(k as u32), p);
                assert_eq!(toward(i, Register::Curt).formal, i.formal);
                formal += usize::from(i.formal);
                all += 1;
            }
        }
        assert!(formal * 100 / all >= 4 && formal * 100 / all <= 18, "{formal} of {all}");
    }

    fn folk(seed: u64) -> Vec<Person> {
        genesis::generate(&world::Params { seed, size: 44, people: 16, ..world::Params::default() }).people
    }

    #[test]
    fn a_profile_is_stable_and_people_differ() {
        let people = folk(1);
        assert!(people.len() > 6);
        let a: Vec<Idiom> = people.iter().map(|p| profile(1, p.id, p)).collect();
        let b: Vec<Idiom> = people.iter().map(|p| profile(1, p.id, p)).collect();
        assert_eq!(a, b);
        let mut distinct = a.clone();
        distinct.sort_by_key(|i| (i.opener, i.yes, i.no, i.thanks, i.farewell, i.hedge));
        distinct.dedup();
        assert!(distinct.len() >= 4, "the town has several ways of talking: {}", distinct.len());
    }

    #[test]
    fn a_short_mood_drops_the_fillers_and_calm_restores_them() {
        let people = folk(2);
        let p = &people[0];
        let base = profile(2, p.id, p);
        assert_eq!(in_mood(base, &Mood::CALM), base);
        let sharp = Mood { anger: 90, ..Mood::CALM };
        let short = in_mood(base, &sharp);
        assert_eq!(short.opener, 0);
        assert_eq!(in_mood(base, &Mood::CALM), base);
    }

    #[test]
    fn a_hesitation_belongs_to_the_anxious() {
        let people = folk(1);
        let nervous = people.iter().max_by_key(|p| p.temperament.neuroticism.0).expect("a resident");
        let n = (1..=1000u64).filter(|&l| hesitates(1, l, nervous.id, nervous, 20)).count();
        assert!(n > 0 && n < 500, "{n} of 1000");
        for p in &people {
            assert!((1..=1000u64).all(|l| !hesitates(1, l, p.id, p, 0)), "a calm speaker never hesitates");
        }
    }

    #[test]
    fn the_indices_are_in_range() {
        for p in folk(3) {
            let i = profile(3, p.id, &p);
            assert!(i.opener < IDIOM_SIZES[0] && i.yes < IDIOM_SIZES[1] && i.no < IDIOM_SIZES[2] && i.thanks < IDIOM_SIZES[3] && i.farewell < IDIOM_SIZES[4] && i.hedge < IDIOM_SIZES[5]);
        }
    }

    fn said(i: Idiom, act: lingua::acts::Act, with: Option<lingua::speech_plan::Content>) -> String {
        use lingua::marks::{Certainty, Register};
        use lingua::speech_plan::{LanguageContext, SpeechPlan, Utterance};
        use lingua::voice::Variation;
        let _ = crate::answer::old_composer();
        let plan = SpeechPlan { utt: Utterance { act, content: with, cue: None }, certainty: Certainty::Sure, register: Register::Plain, emoji: false };
        crate::test_tongue::tongue().realize_varied(&plan, &LanguageContext::everything(), Variation { idiom: i, ..Default::default() }).text
    }

    #[test]
    fn two_residents_word_the_same_message_differently_and_each_the_same_way_each_time() {
        use lingua::acts::Act;
        let people = folk(1);
        for act in [Act::Thank, Act::Farewell, Act::Accept, Act::Refuse] {
            let mine: Vec<String> = people.iter().map(|p| said(profile(1, p.id, p), act, None)).collect();
            let again: Vec<String> = people.iter().map(|p| said(profile(1, p.id, p), act, None)).collect();
            assert_eq!(mine, again, "{act:?}: the same resident, the same words");
            let mut distinct = mine.clone();
            distinct.sort();
            distinct.dedup();
            assert!(distinct.len() >= 2, "{act:?}: {distinct:?}");
        }
    }

    #[test]
    fn a_short_mood_words_it_shortly_then_the_calm_returns() {
        use lingua::acts::Act;
        let people = folk(1);
        let p = people.iter().find(|p| profile(1, p.id, p).thanks > 1).expect("someone who thanks at length");
        let calm = profile(1, p.id, p);
        let sharp = in_mood(calm, &Mood { anger: 90, ..Mood::CALM });
        assert_ne!(said(calm, Act::Thank, None), said(sharp, Act::Thank, None));
        assert_eq!(said(in_mood(calm, &Mood::CALM), Act::Thank, None), said(calm, Act::Thank, None));
    }

    #[test]
    fn two_speakers_keep_their_own_voice_toward_two_relations_calm_or_upset() {
        use lingua::marks::Register;
        let people = folk(1);
        let profiles: Vec<Idiom> = people.iter().map(|p| profile(1, p.id, p)).collect();
        let (a, b) = (profiles[0], *profiles.iter().find(|i| voice(i) != voice(&profiles[0])).expect("a second voice in the town"));
        let upset = Mood { anger: 90, ..Mood::CALM };
        for (speaker, other) in [(a, b), (b, a)] {
            for register in [Register::Warm, Register::Curt] {
                for mood in [&Mood::CALM, &upset] {
                    let styled = style(speaker, register, mood);
                    assert_eq!(voice(&styled), voice(&speaker), "{register:?}: no relation and no mood takes the voice away");
                    assert_ne!(voice(&styled), voice(&other), "the other speaker is not mistaken for this one");
                    assert_eq!(styled, style(speaker, register, mood), "the same person toward the same one in the same mood is the same");
                }
            }
        }
    }

    #[test]
    fn the_relation_shortens_the_courtesies_and_the_mood_decides_over_it_then_the_calm_returns() {
        use lingua::marks::Register;
        let people = folk(1);
        let wordy = people.iter().map(|p| profile(1, p.id, p)).find(|i| i.opener > 0 || i.thanks > 1 || i.farewell > 1).expect("someone with courtesies");
        let curt = style(wordy, Register::Curt, &Mood::CALM);
        assert_eq!((curt.opener, curt.thanks <= 1, curt.farewell <= 1), (0, true, true));
        assert_ne!(curt, wordy, "a curt answer to one it owes nothing is not the whole of the profile");
        for register in [Register::Warm, Register::Polite, Register::Plain] {
            assert_eq!(style(wordy, register, &Mood::CALM), wordy);
        }
        let upset = Mood { anger: 90, ..Mood::CALM };
        assert_eq!(style(wordy, Register::Warm, &upset), style(wordy, Register::Curt, &upset), "a short mood is short toward a friend too");
        assert_eq!(style(wordy, Register::Warm, &Mood::CALM), wordy, "the calm gives the profile back");
    }

    #[test]
    fn each_strong_feeling_shortens_one_speaker_alike_and_two_speakers_stay_apart_under_the_same_feeling() {
        let people = folk(1);
        let profiles: Vec<Idiom> = people.iter().map(|p| profile(1, p.id, p)).collect();
        let a = *profiles.iter().find(|i| i.opener > 0 || i.thanks > 1 || i.farewell > 1).expect("someone with courtesies");
        let b = *profiles.iter().find(|i| voice(i) != voice(&a)).expect("a second voice in the town");
        let feelings = [
            Mood { anxiety: 100, ..Mood::CALM },
            Mood { fear: 100, ..Mood::CALM },
            Mood { anger: 100, ..Mood::CALM },
            Mood { sadness: 100, ..Mood::CALM },
            Mood { shame: 100, ..Mood::CALM },
            Mood { guilt: 100, ..Mood::CALM },
            Mood { hungry: true, ..Mood::CALM },
        ];
        let mut shortened = 0;
        for mood in &feelings {
            let (sa, sb) = (in_mood(a, mood), in_mood(b, mood));
            // The same speaker: the fillers go and the voice stays (the calm giving the profile back is pinned by the tests above).
            assert_eq!(voice(&sa), voice(&a), "{mood:?}: a feeling does not change which word the speaker says for yes");
            if sa != a {
                shortened += 1;
                assert_eq!((sa.opener, sa.thanks <= 1, sa.farewell <= 1), (0, true, true), "{mood:?}");
            }
            // Two different speakers under the very same feeling are still two voices.
            assert_ne!(voice(&sa), voice(&sb), "{mood:?}: the other speaker is not mistaken for this one");
        }
        assert!(shortened > 0, "at least one feeling shortens this speaker's courtesies");
    }
}
