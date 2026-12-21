//! The announcements: what the town's people listen to (`heed`), the notice board (`notice`) and a claim
//! said by nobody in particular (`plain`). They word facts; they never choose an act or add a deed.

use super::*;

/// Who people listen to, as one person sees it: the first and second by
/// standing, who speaks for the town, and whether the speaker doubts the first.
pub struct Heed {
    pub first: PersonId,
    pub second: Option<PersonId>,
    pub office: Option<PersonId>,
    pub doubt: bool,
}

/// The answer to "who do people listen to here?" from `speaker`.
pub fn heed(h: &Heed, speaker: PersonId, names: &dyn Namer, seed: u64) -> String {
    let n = |p: PersonId| if p == speaker { "me".to_string() } else { names.person(p) };
    let k = draw_below(seed, stream::VOICE, 0x4845_4544, 0, 0, 2) as usize;
    let mut out = match (h.first == speaker, h.second) {
        (true, Some(b)) => format!("{} Folk here come to me, mostly; after me, to {}.", ["Well,", "If I may say so,"][k], n(b)),
        (true, None) => "Folk here come to me, mostly.".to_string(),
        (false, Some(b)) => [format!("Most here listen to {}, and after that to {}.", n(h.first), n(b)), format!("Ask anyone: {} has the town's ear, then {}.", n(h.first), n(b))][k].clone(),
        (false, None) => format!("Most here listen to {}.", n(h.first)),
    };
    match h.office {
        Some(o) if o == h.first => out.push_str([" They speak for the town as well.", " I speak for the town as well."][(o == speaker) as usize]),
        Some(o) if o == speaker => out.push_str(" I speak for the town, but that is not the same thing."),
        Some(o) => out.push_str(&format!(" {} speaks for the town, but that is not the same thing.", n(o))),
        None => {}
    }
    if h.doubt {
        out.push_str(" Not that I would.");
    }
    out
}

/// One entry of a notice board, as facts. `notice` words it. The board speaks
/// to nobody in particular: every person is named, none is "I" or "you".
#[derive(Clone, PartialEq, Eq)]
pub enum Notice {
    /// The town's trouble: a boar ruining the fields by a place, since a day.
    Trouble { place: PlaceId, since: u32 },
    /// A frame the board states as fact: a deed or an incident.
    Fact(Box<Claim>),
    /// A frame the town's talk holds strongly, given as talk.
    Talk(Box<Claim>),
    /// Two people quarrelled on a day.
    Quarrel { a: PersonId, b: PersonId, day: u32 },
    /// The price of one of an item at a place moved between yesterday and today.
    Price { item: &'static str, place: PlaceId, before: u32, now: u32 },
    /// What the town's common stores hold, in days of food.
    Stores { days: u16 },
    /// A place keeps these opening hours.
    Hours { place: PlaceId, open: u8, close: u8 },
    /// Nothing out of the ordinary happened on a day.
    Quiet { day: u32 },
    /// How many people live in the town.
    Folk { count: u16 },
}

/// Printed as it was when it held a frame: a claim shows its view, so every text that digests a
/// board note keeps its bytes (the view goes with 4L1h, and the pins are re-recorded then).
impl std::fmt::Debug for Notice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Notice::Trouble { place, since } => f.debug_struct("Trouble").field("place", place).field("since", since).finish(),
            Notice::Fact(c) => f.debug_tuple("Fact").field(c).finish(),
            Notice::Talk(c) => f.debug_tuple("Talk").field(c).finish(),
            Notice::Quarrel { a, b, day } => f.debug_struct("Quarrel").field("a", a).field("b", b).field("day", day).finish(),
            Notice::Price { item, place, before, now } => f.debug_struct("Price").field("item", item).field("place", place).field("before", before).field("now", now).finish(),
            Notice::Stores { days } => f.debug_struct("Stores").field("days", days).finish(),
            Notice::Hours { place, open, close } => f.debug_struct("Hours").field("place", place).field("open", open).field("close", close).finish(),
            Notice::Quiet { day } => f.debug_struct("Quiet").field("day", day).finish(),
            Notice::Folk { count } => f.debug_struct("Folk").field("count", count).finish(),
        }
    }
}

impl Notice {
    /// `Notice::Fact` of a claim.
    pub fn fact(c: &Claim) -> Notice {
        Notice::Fact(Box::new(c.clone()))
    }

    /// `Notice::Talk` of a claim.
    pub fn talk(c: &Claim) -> Notice {
        Notice::Talk(Box::new(c.clone()))
    }

    /// The claim of a `Fact` or a `Talk`; none for the other kinds.
    pub fn claim(&self) -> Option<&Claim> {
        match self {
            Notice::Fact(c) | Notice::Talk(c) => Some(c),
            _ => None,
        }
    }
}

/// Nobody: the board's voice, which is neither speaker nor listener of any line.
const BOARD: PersonId = PersonId(u32::MAX - 1);

/// One line for the notice board, in plain words that fit one or two rows.
pub fn notice(n: &Notice, today: u32, names: &dyn Namer, seed: u64) -> String {
    let frame = Utterance { act: Act::Tell, tone: Tone::Plain, claim: None, evidence: None, source: None, confidence: Unit::ONE, about: None };
    let sp = Speaker { id: BOARD, wits: 5, warmth: 5, tension: Tension::default() };
    let cx = Cx { f: &frame, sp: &sp, li: PersonId(u32::MAX), today, n: names, seed, lv: 1, front: true };
    let k = draw_below(seed, stream::VOICE, 0x4E4F_5449, 0, today as u64, 2);
    let line = match n {
        &Notice::Trouble { place, since } => {
            let when = cx.when(since);
            [format!("A boar is ruining the fields by {}. It was first seen {when}", names.place(place)),
             format!("Beware: a boar is loose in the fields by {}, first seen {when}", names.place(place))][k as usize].clone()
        }
        Notice::Fact(c) => cx.clause(&face(c), false, false),
        Notice::Talk(c) => format!("{}: {}", ["It is said", "Talk in the town has it"][k as usize], cx.clause(&face(c), false, false)),
        &Notice::Quarrel { a, b, day } => format!("{} and {} {} {}", names.person(a), names.person(b), lingua::english::morph::verb_form("quarrel", lingua::english::morph::VForm::Past), cx.when(day)),
        &Notice::Price { item, place, before, now } => {
            let (way, article) = (if now > before { "up" } else { "down" }, lingua::english::noungroup::article_a(item));
            format!("{article} {item} costs {} at {}, {way} from {}", coins(now), names.place(place), num(before))
        }
        &Notice::Stores { days } => match days {
            0 => "The common stores are empty".to_string(),
            1 => "The common stores hold food for one more day".to_string(),
            d => format!("The common stores hold food for about {} days", num(d as u32)),
        },
        &Notice::Hours { place, open, close } => format!("{} is open from {open}:00 to {close}:00", names.place(place)),
        &Notice::Quiet { day } => format!("Nothing out of the ordinary was reported {}", cx.when(day)),
        &Notice::Folk { count } => format!("{} people live in the town", num(count as u32)),
    };
    format!("{}.", cap(split(&line).0))
}

/// A claim said plainly by nobody in particular, as one sentence: "Someone
/// was attacked outside the town, not long ago." Every mode and every level
/// of detail; a question ends in a question mark.
pub fn plain(c: &Claim, today: u32, names: &dyn Namer) -> String {
    let f = &face(c);
    let frame = Utterance { act: Act::Tell, tone: Tone::Plain, claim: Some(c.clone()), evidence: None, source: None, confidence: Unit::ONE, about: None };
    let sp = Speaker { id: BOARD, wits: 5, warmth: 5, tension: Tension::default() };
    let cx = Cx { f: &frame, sp: &sp, li: PersonId(u32::MAX), today, n: names, seed: 0, lv: 1, front: false };
    let line = cx.sentence(f, false, false);
    let (core, mark) = split(&line);
    format!("{}{mark}", cap(core))
}
