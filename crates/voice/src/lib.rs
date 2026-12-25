//! Turns a moment into one short line of speech, by rules and small tables.
//!
//! Lines are built from a head and a tail picked from the cell that fits the
//! occasion and the speaker's tension, then coloured by temperament, activity,
//! hour and the town's mood. Everything is a pure function of the cue.
#![forbid(unsafe_code)]

use kernel::{draw_below, stream, Unit};
use world::{Activity, Person, Tension};

/// Why someone is speaking.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Occasion {
    /// Said in passing, to nobody in particular.
    Passing,
    /// The player walked up and addressed them.
    Addressed,
    /// A calm exchange with another local.
    Chat,
    /// A quarrel with another local.
    Quarrel,
    /// Just after a shock.
    Startled,
    /// Telling `other` about trouble the speaker heard of.
    Rumour,
}

/// Everything the voice may use. It must not invent facts beyond these.
pub struct Cue<'a> {
    /// Who speaks.
    pub speaker: &'a Person,
    /// The speaker's tension now.
    pub tension: Tension,
    /// What the speaker is doing.
    pub activity: Activity,
    /// Why the speaker is speaking.
    pub occasion: Occasion,
    /// Hour of the day, 0 to 23.
    pub hour: u32,
    /// The locality's mood.
    pub mood: Tension,
    /// The locality's name.
    pub town: &'a str,
    /// The other local in a chat or quarrel.
    pub other: Option<&'a Person>,
    /// Varies the choice among lines that fit. The same cue and salt give the same line.
    pub salt: u64,
}

/// Something that can word a cue.
pub trait Voice {
    /// One line, at most 72 characters, printable ASCII only.
    fn say(&mut self, cue: &Cue) -> String;
}

/// The built-in voice: rules and small tables.
pub struct RuleVoice;

/// The longest line, in characters.
const MAX_LEN: usize = 72;

/// A cell holds heads and tails, each list separated by `|`.
type Cell = (&'static str, &'static str);

/// Tones: calm, then anxious, irritable and suspicious, each middling and high.
const TONES: usize = 7;

const PASSING: [Cell; TONES] = [
    ("Fine {d}.|Hm, hm.|Ah, well.", "Work keeps a body well.|The {r}'s lot is a good one.|Nothing amiss in {t}."),
    ("Hope it holds.|Oh dear.|Not sure why.", "I cannot settle today.|Something feels unsteady.|My hands will not be still."),
    ("I cannot breathe easy.|Something is wrong.|Oh, dear me.", "I know it in my bones.|What is coming to us?|I should not be out here."),
    ("Tsk.|Hmph.|Pah.", "Everything takes too long.|The {r}'s work is thankless.|I have had enough of it."),
    ("Bah, this wretched day.|Enough!|Blast it all.", "I will snap at the next fool.|Not one thing goes right.|Mind your step near me."),
    ("Hm.|Mind you.|Strange times.", "Some say less than they know.|Who is that, over there?|I keep my eyes open now."),
    ("Someone is lying.|Watch them all.|Say nothing.", "Walls have ears in {t}.|I trust no one lately.|They are hiding something."),
];

const ADDRESSED: [Cell; TONES] = [
    ("Well met, stranger.|Good {d} to you.|Hello there, traveller.", "Welcome to {t}.|Ask what you like.|Can I help you at all?"),
    ("Oh! Hello.|Yes? Quickly now.|Good {d}, I suppose.", "What brings you to {t}?|Is something the matter?|I am a little hurried."),
    ("Oh no, who are you?|Please, be quick.|You startled me.", "I cannot talk long.|Is there trouble behind you?|I must get on, truly."),
    ("What do you want?|Yes?|Make it short.", "I have work to do.|I have no time for this.|Out with it, then."),
    ("Not now!|What? Speak up!|Go away.", "I am in no mood.|Do not try me.|Find someone else to bother."),
    ("Who sent you?|You are new here.|Hm, a stranger.", "What is your business in {t}?|Where do you come from?|State your purpose."),
    ("I do not know you.|Keep your distance.|Stay back, stranger.", "I know nothing, understand?|Who are you working for?|Do not follow me."),
];

const CHAT: [Cell; TONES] = [
    ("{o}, good {d}.|Ah, {o}.|Hello, {o}.", "How goes the work?|Fine {d} in {t}.|Have you eaten yet?"),
    ("{o}, have you heard?|Oh, {o}.|{o}, a word.", "I am uneasy of late.|Do you feel it too?|Something is off in {t}."),
    ("{o}, I am afraid.|{o}, please.|Oh, {o}.", "I cannot sleep for it.|Tell me it will pass.|What shall we do?"),
    ("{o}, really.|Hmph, {o}.|Listen, {o}.", "You are in my way again.|You talk too much.|I am tired of all this."),
    ("{o}, enough!|Hold your tongue, {o}!|{o}, I warn you.", "I will not hear it.|I have had my fill of you.|Say that once more."),
    ("{o}, tell me true.|Hm, {o}.|{o}, a question.", "Where were you last night?|What do you know of it?|Who have you been talking to?"),
    ("{o}, I see you.|Careful, {o}.|{o}, listen close.", "I know what you are about.|Do not lie to me.|We are watched, you know."),
];

const QUARREL: [Cell; TONES] = [
    ("{o}, now.|Come, {o}.|Easy, {o}.", "We can sort this calmly.|I think you are mistaken.|Let us not fall out."),
    ("{o}, please.|{o}, wait.|Oh, {o}.", "I do not want to quarrel.|Why must it come to this?|I am not sure I follow."),
    ("{o}, stop!|Do not shout, {o}!|{o}, I beg you.", "You are frightening me.|I cannot bear this.|Leave it, please, leave it."),
    ("{o}, you are wrong.|Hah, {o}.|You again, {o}?", "That is not how it was.|You never listen.|I will not be told."),
    ("{o}, you fool!|Out of my sight, {o}!|{o}, I am done!", "I will not stand for it.|Come near me and see.|You will answer for this."),
    ("{o}, I wonder.|You say so, {o}?|Hm, {o}.", "Your tale does not hold.|Why would you say that?|I do not believe you."),
    ("{o}, liar!|I saw you, {o}.|Do not smile, {o}.", "You are hiding something.|You are not what you seem.|I will tell all I know."),
];

const STARTLED: [Cell; TONES] = [
    ("Oh!|Whoa there.|My word.", "That gave me a start.|I did not see you there.|Well, I never."),
    ("Oh no!|What was that?|Ah!", "My heart is racing.|Did you hear it?|Who is there?"),
    ("Help!|Oh no, oh no!|What was that?!", "Something is terribly wrong.|Run, quick!|I knew it, I knew it."),
    ("Hey!|Watch it!|Hmph!", "Mind where you go.|You nearly had me over.|Give a body warning."),
    ("Fool!|You wretch!|By the stones!", "I could strike you for that.|Do that again and see.|Get away from me."),
    ("Who is that?|Hm!|Eh?", "Who is creeping about?|Show yourself.|That was no accident."),
    ("Who goes there?|Stay back!|Not a step more!", "I knew someone was near.|Who sent you?|I saw that. I saw that."),
];

const RUMOUR: [Cell; TONES] = [
    ("Did you hear, {o}?|A word this {d}, {o}.|Only a small tale, {o}.", "There was some bother in {t}.|Likely it is nothing much.|Folk exaggerate, as ever."),
    ("Oh, {o}, I heard a thing.|They say something bad happened.|Have you heard of the trouble?", "I hope it is not near us.|I am uneasy about it.|Someone may be hurt by it."),
    ("Oh, {o}, something dreadful was done!|They say someone was badly harmed.|Oh no, {o}, I am frightened.", "I cannot stop shaking over it.|Who will be next, I wonder?|Take care tonight, I beg you."),
    ("They say it was someone's fault.|Some fool has stirred up trouble.|{o}, I heard a bad tale.", "Those in charge did nothing.|Folk here never learn.|It is the same old bother again."),
    ("{o}, someone brought this on us!|Some fool is to blame, mark me.|Who let this happen, I ask you?", "Someone must answer for it.|I will name no one, but I know.|I have had enough of their doings."),
    ("{o}, I heard something odd.|Hm, {o}, a little bird told me.|Someone in {t} knows more than they say.", "Ask who was about that night.|I have my own thoughts on it.|Keep your counsel for now."),
    ("{o}, there is a hand in this.|Someone we know is in it.|Mind who you trust, {o}.", "Do not trust the quiet ones.|I will not say who, not yet.|Watch who comes and goes now."),
];

/// Remarks of a calm speaker when the town is on edge.
const MOOD_REMARKS: &str =
    "Everyone is on edge today.|{t} feels restless of late.|Folk are short with one another.|Tempers run high in {t}.";
/// Kind additions from a warm speaker.
const WARM_EXTRA: &str = "Mind how you go.|Look in again soon.|Be well.";
/// Additions from a sociable speaker.
const SOCIAL_EXTRA: &str = "Stay and talk a while.|There is always news.|Sit, if you have time.";
/// The curt addition of a cold speaker to a stranger.
const COLD_EXTRA: &str = "Be brief about it.|Do not dawdle.";
/// What a calm speaker mutters in passing, by activity.
const ACTIVITY_EXTRA: [&str; 7] = [
    "So tired, still.",
    "Home soon.",
    "Work will not wait.",
    "I am hungry.",
    "Good to see faces.",
    "Errands, errands.",
    "A quiet prayer today.",
];

/// All the text the tables hold, for the size check.
#[cfg(test)]
fn all_tables() -> Vec<&'static str> {
    let mut all = vec![MOOD_REMARKS, WARM_EXTRA, SOCIAL_EXTRA, COLD_EXTRA];
    all.extend(ACTIVITY_EXTRA);
    for table in [&PASSING, &ADDRESSED, &CHAT, &QUARREL, &STARTLED, &RUMOUR] {
        for (h, t) in table.iter() {
            all.push(h);
            all.push(t);
        }
    }
    all
}

/// The tone of a tension: 0 when calm, else the strongest part and whether it is high.
fn tone(t: Tension) -> usize {
    let (a, i, s) = (t.anxiety.0, t.irritability.0, t.suspicion.0);
    let top = a.max(i).max(s);
    let strength = if top < Unit::from_percent(30).0 {
        return 0;
    } else if top < Unit::from_percent(44).0 {
        0
    } else {
        1
    };
    let part = if top == i {
        1
    } else if top == a {
        0
    } else {
        2
    };
    1 + part * 2 + strength
}

/// Picks one item of a `|` separated list.
fn pick(list: &'static str, cue: &Cue, slot: u64) -> &'static str {
    let n = list.split('|').count() as u32;
    let k = draw_below(cue.salt, stream::VOICE, cue.speaker.id.0 as u64, slot, cue.occasion as u64, n);
    list.split('|').nth(k as usize).unwrap_or("")
}

fn first_name(p: &Person) -> &str {
    match p.name.split_whitespace().next() {
        Some(n) => n,
        None => "friend",
    }
}

fn part_of_day(hour: u32) -> &'static str {
    match hour {
        5..=11 => "morning",
        12..=17 => "afternoon",
        18..=21 => "evening",
        _ => "night",
    }
}

/// Fills the placeholders of a fragment.
fn fill(text: &str, cue: &Cue) -> String {
    let trade = if cue.speaker.trade.is_empty() { "labour" } else { cue.speaker.trade.as_str() };
    let other = cue.other.map_or("friend", first_name);
    text.replace("{o}", other)
        .replace("{t}", cue.town)
        .replace("{r}", trade)
        .replace("{d}", part_of_day(cue.hour))
}

impl Voice for RuleVoice {
    fn say(&mut self, cue: &Cue) -> String {
        self.line_named(cue).0
    }
}

impl RuleVoice {
    /// Whether the spoken template actually included the addressee's name.
    pub fn line_named(&self, cue: &Cue) -> (String, bool) {
        let tone = tone(cue.tension);
        let cell = match cue.occasion {
            Occasion::Passing => PASSING,
            Occasion::Addressed => ADDRESSED,
            Occasion::Chat => CHAT,
            Occasion::Quarrel => QUARREL,
            Occasion::Startled => STARTLED,
            Occasion::Rumour => RUMOUR,
        }[tone];
        let calm = tone == 0;
        let talk = matches!(cue.occasion, Occasion::Passing | Occasion::Addressed | Occasion::Chat | Occasion::Rumour);
        let t = &cue.speaker.temperament;

        let named;
        let mut line = if calm && talk && cue.mood.level().0 >= Unit::from_percent(33).0 && pick("a|b", cue, 9) == "a" {
            let words = pick(MOOD_REMARKS, cue, 4);
            named = words.contains("{o}");
            fill(words, cue)
        } else {
            let (a, b) = (pick(cell.0, cue, 1), pick(cell.1, cue, 2));
            let (head, tail) = (fill(a, cue), fill(b, cue));
            let both = format!("{head} {tail}");
            if both.len() <= MAX_LEN {
                named = a.contains("{o}") || b.contains("{o}");
                both
            } else if head.len() <= MAX_LEN {
                named = a.contains("{o}");
                head
            } else {
                named = b.contains("{o}");
                tail
            }
        };

        let extra = if !calm {
            ""
        } else if cue.occasion == Occasion::Passing {
            ACTIVITY_EXTRA[cue.activity as usize]
        } else if cue.occasion == Occasion::Addressed && t.warmth.0 <= Unit::from_percent(30).0 {
            pick(COLD_EXTRA, cue, 5)
        } else if talk && t.warmth.0 >= Unit::from_percent(60).0 && pick("a|b", cue, 6) == "a" {
            pick(WARM_EXTRA, cue, 7)
        } else if talk && t.sociability.0 >= Unit::from_percent(60).0 {
            pick(SOCIAL_EXTRA, cue, 8)
        } else {
            ""
        };
        if !extra.is_empty() && line.len() + 1 + extra.len() <= MAX_LEN && pick("a|b", cue, 3) == "a" {
            line.push(' ');
            line.push_str(extra);
        }

        let mut line: String = line.chars().filter(|c| c.is_ascii_graphic() || *c == ' ').collect();
        line.truncate(MAX_LEN);
        (line, named && cue.other.is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kernel::{PersonId, PlaceId};
    use std::collections::BTreeSet;
    use world::{Look, Slot};

    fn person(id: u32, name: &str, trade: &str, warm: u8, social: u8) -> Person {
        let p = Unit::from_percent;
        Person {
            id: PersonId(id),
            name: name.to_string(),
            trade: trade.to_string(),
            age: 30,
            sex: world::Sex::Man,
            look: Look::default(),
            temperament: world::Temperament {
                openness: Unit::HALF,
                discipline: Unit::HALF,
                sociability: p(social),
                warmth: p(warm),
                neuroticism: Unit::HALF,
            },
            home: PlaceId(0),
            work: PlaceId(0),
            routine: vec![Slot { minute: 0, activity: Activity::Work, place: PlaceId(0) }],
            rest: Tension::ZERO,
            sheet: world::Sheet::new([5; 7], [world::Skill::Read, world::Skill::Speak, world::Skill::Charm]),
            character: world::Character::MID,
        }
    }

    fn tension(part: usize, pct: u8) -> Tension {
        let mut t = Tension::ZERO;
        let v = Unit::from_percent(pct);
        match part {
            0 => t.anxiety = v,
            1 => t.irritability = v,
            _ => t.suspicion = v,
        }
        t
    }

    const OCCASIONS: [Occasion; 6] = [
        Occasion::Passing,
        Occasion::Addressed,
        Occasion::Chat,
        Occasion::Quarrel,
        Occasion::Startled,
        Occasion::Rumour,
    ];

    fn grid(mut f: impl FnMut(&Cue, String)) {
        let people = [
            person(1, "Alda Brook", "farmer", 80, 80),
            person(2, "Bren Hale", "smith", 20, 20),
            person(3, "Cora Vane", "weaver", 50, 50),
        ];
        let other = person(9, "Edric Moss", "miller", 50, 50);
        let acts = [Activity::Sleep, Activity::Home, Activity::Work, Activity::Meal, Activity::Social, Activity::Errand, Activity::Worship];
        let mut voice = RuleVoice;
        for occasion in OCCASIONS {
            for part in 0..3 {
                for pct in [10, 37, 90] {
                    for (pi, speaker) in people.iter().enumerate() {
                        for salt in 0..20u64 {
                            for mood in [Tension::ZERO, tension(1, 60)] {
                                let cue = Cue {
                                    speaker,
                                    tension: tension(part, pct),
                                    activity: acts[(salt as usize + pi) % 7],
                                    occasion,
                                    hour: (salt as u32 * 5 + pi as u32) % 24,
                                    mood,
                                    town: "Harrowmere",
                                    other: Some(&other),
                                    salt,
                                };
                                let line = voice.say(&cue);
                                f(&cue, line);
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn every_line_is_short_printable_ascii() {
        grid(|_, line| {
            assert!(!line.is_empty());
            assert!(line.len() <= 72, "too long: {line}");
            assert!(line.chars().all(|c| c.is_ascii_graphic() || c == ' '), "bad char: {line}");
            assert!(!line.contains('{'), "unfilled: {line}");
        });
    }

    #[test]
    fn the_same_cue_gives_the_same_line() {
        let speaker = person(1, "Alda Brook", "farmer", 80, 80);
        let cue = Cue {
            speaker: &speaker,
            tension: tension(1, 50),
            activity: Activity::Work,
            occasion: Occasion::Addressed,
            hour: 9,
            mood: Tension::ZERO,
            town: "Harrowmere",
            other: None,
            salt: 7,
        };
        assert_eq!(RuleVoice.say(&cue), RuleVoice.say(&cue));
    }

    #[test]
    fn different_salts_give_different_lines() {
        let speaker = person(1, "Alda Brook", "farmer", 50, 50);
        let mut seen = BTreeSet::new();
        for salt in 0..40 {
            let cue = Cue {
                speaker: &speaker,
                tension: tension(2, 50),
                activity: Activity::Work,
                occasion: Occasion::Addressed,
                hour: 9,
                mood: Tension::ZERO,
                town: "Harrowmere",
                other: None,
                salt,
            };
            seen.insert(RuleVoice.say(&cue));
        }
        assert!(seen.len() >= 4, "only {} lines", seen.len());
    }

    #[test]
    fn the_grid_has_at_least_300_distinct_lines() {
        let mut seen = BTreeSet::new();
        grid(|_, line| {
            seen.insert(line);
        });
        assert!(seen.len() >= 300, "only {} lines", seen.len());
    }

    #[test]
    fn the_grid_has_at_least_24_distinct_rumour_lines() {
        let mut seen = BTreeSet::new();
        grid(|cue, line| {
            if cue.occasion == Occasion::Rumour {
                seen.insert(line);
            }
        });
        assert!(seen.len() >= 24, "only {} rumour lines", seen.len());
    }

    #[test]
    fn irritable_lines_differ_from_calm_ones() {
        for occasion in OCCASIONS {
            let speaker = person(1, "Alda Brook", "farmer", 50, 50);
            let say = |t, salt| {
                let cue = Cue {
                    speaker: &speaker,
                    tension: t,
                    activity: Activity::Work,
                    occasion,
                    hour: 9,
                    mood: Tension::ZERO,
                    town: "Harrowmere",
                    other: None,
                    salt,
                };
                RuleVoice.say(&cue)
            };
            let calm: BTreeSet<String> = (0..30).map(|s| say(Tension::ZERO, s)).collect();
            let angry: BTreeSet<String> = (0..30).map(|s| say(tension(1, 90), s)).collect();
            assert!(calm.is_disjoint(&angry), "{occasion:?} lines overlap");
        }
    }

    #[test]
    fn the_tables_fit_in_six_kilobytes() {
        let total: usize = all_tables().iter().map(|s| s.len()).sum();
        assert!(total < 6000, "tables hold {total} bytes");
    }
}
