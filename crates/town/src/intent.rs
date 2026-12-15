//! Intents: the closed set of what a person may set out to do about what they
//! learnt, each with exact fields and a one-line spelling, and the door
//! through which one is chosen.
//!
//! `Will` is that door. `Rules` stands behind it now: a score of pressure,
//! weight and fit with a seeded draw. A network that weighs the same
//! `Weighing` can stand behind it later, as `overmind::Policy` is for talk.

use know::claim::Claim;
use kernel::{PersonId, PlaceId};
use overmind::spell_claim;
use world::{Frame, Names, Thing};

use crate::drive::{Drive, Vector};

/// How many kinds of intent there are.
pub const KINDS: usize = 8;
/// A second intent from the same frame is formed only from this score up.
const SECOND: u8 = 45;
/// The score of doing nothing, before the person's lean.
const IDLE: i32 = 22;

/// One intent, with everything needed to carry it out.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Intent {
    /// Seek out one person and tell them the frame.
    Tell { to: PersonId, claim: Frame },
    /// Seek out one's own people (household and closest friends) and tell each of them.
    Warn { claim: Frame },
    /// Keep away from a place until the end of a day.
    Avoid { place: PlaceId, until: u32 },
    /// Seek out a person who may know more and ask them; `claim` is what one holds.
    Ask { of: PersonId, claim: Frame },
    /// Go to the board and post the frame as a warning or a notice.
    Post { claim: Frame },
    /// Go to the board and post a wish, with a reward in coins.
    Request { want: Frame, reward: u16 },
    /// Seek out a person and offer them help, work or goods.
    Offer { to: PersonId, thing: Thing },
    /// Let it be.
    Nothing,
}

/// The kind of an intent, without its fields.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Kind {
    Tell,
    Warn,
    Avoid,
    Ask,
    Post,
    Request,
    Offer,
    Nothing,
}

impl Kind {
    pub const ALL: [Kind; KINDS] = [Kind::Tell, Kind::Warn, Kind::Avoid, Kind::Ask, Kind::Post, Kind::Request, Kind::Offer, Kind::Nothing];

    /// The word in an `INTEND` line.
    pub fn word(self) -> &'static str {
        ["tell", "warn", "avoid", "ask", "post", "request", "offer", "nothing"][self as usize]
    }

    /// How much the intent serves each drive, in percent, in the order of `Drive::ALL`.
    fn serves(self) -> [u32; 5] {
        match self {
            Kind::Tell => [10, 0, 60, 40, 0],
            Kind::Warn => [70, 0, 50, 0, 0],
            Kind::Avoid => [90, 0, 0, 0, 0],
            Kind::Ask => [10, 0, 0, 0, 90],
            Kind::Post => [40, 10, 0, 60, 0],
            Kind::Request => [50, 60, 0, 0, 0],
            Kind::Offer => [0, 30, 20, 70, 0],
            Kind::Nothing => [0; 5],
        }
    }
}

fn thing_word(t: Thing, n: &dyn Names) -> String {
    match t {
        Thing::Item(i) => n.item(i).split_whitespace().collect::<Vec<_>>().join("-"),
        Thing::Coins(c) => format!("{c}-coins"),
        Thing::Help => "help".into(),
        Thing::Work => "work".into(),
        _ => "goods".into(),
    }
}

/// A name as one lower-case token.
fn token(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join("-").to_lowercase()
}

impl Intent {
    pub fn kind(&self) -> Kind {
        match self {
            Intent::Tell { .. } => Kind::Tell,
            Intent::Warn { .. } => Kind::Warn,
            Intent::Avoid { .. } => Kind::Avoid,
            Intent::Ask { .. } => Kind::Ask,
            Intent::Post { .. } => Kind::Post,
            Intent::Request { .. } => Kind::Request,
            Intent::Offer { .. } => Kind::Offer,
            Intent::Nothing => Kind::Nothing,
        }
    }

    /// Tell `to` the claim: the intent carries its view.
    pub fn tell(to: PersonId, c: &Claim) -> Intent {
        Intent::Tell { to, claim: *c.view() }
    }

    /// Warn one's own people of the claim.
    pub fn warn(c: &Claim) -> Intent {
        Intent::Warn { claim: *c.view() }
    }

    /// Ask `of` about the claim.
    pub fn ask(of: PersonId, c: &Claim) -> Intent {
        Intent::Ask { of, claim: *c.view() }
    }

    /// Post the claim on the board.
    pub fn post(c: &Claim) -> Intent {
        Intent::Post { claim: *c.view() }
    }

    /// Post a wish for `want`, with a reward in coins.
    pub fn request(want: &Claim, reward: u16) -> Intent {
        Intent::Request { want: *want.view(), reward }
    }

    /// The claim this intent carries: `Some` for `Tell`, `Warn`, `Ask`, `Post`
    /// and `Request`, whose view is the field; `None` for the rest.
    pub fn claim(&self) -> Option<Claim> {
        match self {
            Intent::Tell { claim, .. } | Intent::Warn { claim } | Intent::Ask { claim, .. } | Intent::Post { claim } => Some(Claim::from_frame(claim)),
            Intent::Request { want, .. } => Some(Claim::from_frame(want)),
            Intent::Avoid { .. } | Intent::Offer { .. } | Intent::Nothing => None,
        }
    }

    /// The intent in one line, in the manner of the operations:
    /// `tell bram attack(...)`, `warn kin attack(...)`, `avoid p15 until:d64`,
    /// `ask bram ask(agent attack(...))`, `post attack(...)`,
    /// `request wants(edda kill(patient:boar)) reward:8`, `offer bram help`, `nothing`.
    pub fn spell(&self, n: &dyn Names) -> String {
        let f = |c: &Frame| spell_claim(&Claim::from_frame(c), n);
        let who = |p: PersonId| token(&n.person(p));
        let word = self.kind().word();
        match *self {
            Intent::Tell { to, claim } => format!("{word} {} {}", who(to), f(&claim)),
            Intent::Warn { claim } => format!("{word} kin {}", f(&claim)),
            Intent::Avoid { place, until } => format!("{word} {} until:d{until}", n.place(place)),
            Intent::Ask { of, claim } => format!("{word} {} {}", who(of), spell_claim(&question_of(&Claim::from_frame(&claim)), n)),
            Intent::Post { claim } => format!("{word} {}", f(&claim)),
            Intent::Request { want, reward } => format!("{word} {} reward:{reward}", f(&want)),
            Intent::Offer { to, thing } => format!("{word} {} {}", who(to), thing_word(thing, n)),
            Intent::Nothing => word.to_string(),
        }
    }
}

/// The question one asks about a vague frame: who did it when the doer is
/// not known exactly, else where, else whether it is so.
pub fn question(f: &Frame) -> Frame {
    use world::{Mode, Ref, Role, Where};
    let role = if !matches!(f.agent, Ref::Person(_) | Ref::Beast(_)) {
        Some(Role::Agent)
    } else if !matches!(f.place, Where::At(_) | Where::Near(_) | Where::Wild(_)) && f.verb.takes(Role::Place) {
        Some(Role::Place)
    } else {
        None
    };
    match role {
        Some(Role::Agent) => Frame { agent: Ref::Unknown, mode: Mode::Asks(Role::Agent), ..*f },
        Some(r) => Frame { place: Where::Unknown, mode: Mode::Asks(r), ..*f },
        None => f.mode(Mode::AsksIf),
    }
}

/// `question` on a claim: the claim of the question about the claim's view.
pub fn question_of(c: &Claim) -> Claim {
    Claim::from_frame(&question(c.view()))
}

/// What a mind weighs when a frame reaches it: the frame, how hard it presses
/// on each drive, how hard each drive presses now, the person's own vector,
/// the intents that fit with their exact fields, and a seeded draw.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Weighing {
    pub who: PersonId,
    pub frame: Frame,
    /// How much the frame bears on each drive, 0 to 100.
    pub press: [u8; 5],
    /// How hard each drive presses on the person now, 0 to 100.
    pub pressure: [u8; 5],
    pub vector: Vector,
    /// The intents that fit, `Nothing` always among them.
    pub options: Vec<Intent>,
    /// True when the frame names the person or one of their own.
    pub own: bool,
    /// A draw from the seed for this weighing.
    pub roll: u64,
}

impl Weighing {
    /// The frame the weighing is about, as a claim.
    pub fn claim(&self) -> Claim {
        Claim::from_frame(&self.frame)
    }
}

/// An intent chosen, with its score (0 to 100) and the drive that weighed most in it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Choice {
    pub intent: Intent,
    pub score: u8,
    pub drive: Drive,
}

/// A mind that turns a weighing into intents: the best one, and at most one
/// more of another kind (two more when the frame is about the person or their
/// own) when it scores high enough. `Nothing` is never chosen beside another.
pub trait Will {
    fn choose(&mut self, w: &Weighing) -> Vec<Choice>;
    /// Stable policy identity for replay admission; unversioned adapters can
    /// still produce diagnostic records but cannot pass replay admission.
    fn version(&self) -> Option<&'static str> { None }
}

/// The hand-written will.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Rules;

impl Rules {
    /// The score of one option and the drive that gave most of it. Each drive
    /// adds `press × serves × (50 + pressure / 2) × (50 + weight)`, scaled
    /// to percent; then come the person's lean toward the kind, and a draw of
    /// 0 to 14. Doing nothing scores 22 plus the lean and the draw.
    pub fn score(w: &Weighing, intent: &Intent, k: usize) -> (u8, Drive) {
        let kind = intent.kind();
        let noise = ((w.roll >> (k * 4 % 60)) % 15) as i32;
        let lean = w.vector.bias[kind as usize] as i32;
        if kind == Kind::Nothing {
            return ((IDLE + lean + noise).clamp(0, 100) as u8, Drive::Curiosity);
        }
        let serves = kind.serves();
        let terms: Vec<u32> = (0..5)
            .map(|d| w.press[d] as u32 * serves[d] / 100 * (50 + w.pressure[d] as u32 / 2) / 100 * (50 + w.vector.weight[d] as u32) / 100)
            .collect();
        let best = (0..5).max_by_key(|&d| (terms[d], 5 - d)).unwrap_or(0);
        let sum: u32 = terms.iter().sum();
        ((sum as i32 + lean + noise).clamp(0, 100) as u8, Drive::ALL[best])
    }
}

impl Will for Rules {
    fn version(&self) -> Option<&'static str> { Some("town-rules-1") }
    fn choose(&mut self, w: &Weighing) -> Vec<Choice> {
        let mut scored: Vec<Choice> = w
            .options
            .iter()
            .enumerate()
            .map(|(k, i)| {
                let (score, drive) = Rules::score(w, i, k);
                Choice { intent: *i, score, drive }
            })
            .collect();
        scored.sort_by(|a, b| b.score.cmp(&a.score).then(a.intent.kind().cmp(&b.intent.kind())));
        let Some(first) = scored.first().copied() else { return Vec::new() };
        if first.intent == Intent::Nothing {
            return vec![first];
        }
        let most = if w.own { 3 } else { 2 };
        let mut out = vec![first];
        for c in scored.into_iter().skip(1) {
            let fresh = !out.iter().any(|o| o.intent.kind() == c.intent.kind());
            if out.len() < most && c.score >= SECOND && fresh && c.intent != Intent::Nothing {
                out.push(c);
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use overmind::spell_frame;
    use world::{Mode, Ref, Role, Verb, When, Where};

    /// The codes of the names the spelling uses (as the pin's).
    struct Codes;

    impl Names for Codes {
        fn person(&self, p: PersonId) -> String { format!("person{}", p.0) }
        fn place(&self, p: PlaceId) -> String { format!("place{}", p.0) }
        fn kind(&self, k: u8) -> String { format!("kind{k}") }
        fn beast(&self, b: u8) -> String { format!("beast{b}") }
        fn item(&self, i: u8) -> String { format!("item{i}") }
        fn feeling(&self, f: u8) -> String { format!("feeling{f}") }
    }

    /// Frames full and vague: a filled claim, a question's blanks, unknown doers.
    fn frames() -> Vec<Frame> {
        vec![
            Frame::new(Verb::Kill).agent(Ref::Person(PersonId(77))).patient(Ref::Beast(3)).thing(Thing::Coins(65535)).at(Where::Near(PlaceId(9))).on(When::About(u32::MAX)).mode(Mode::Asks(Role::Agent)),
            Frame::new(Verb::Give).agent(Ref::Person(PersonId(5))).patient(Ref::Person(PersonId(6))).thing(Thing::Work),
            Frame::new(Verb::Attack).agent(Ref::Unknown).patient(Ref::SomeBeast).at(Where::Unknown),
            Frame::new(Verb::Kill).agent(Ref::Someone).patient(Ref::Unspecified).mode(Mode::Maybe),
            Frame::new(Verb::Steal).agent(Ref::Town).patient(Ref::Kind(2)).thing(Thing::Feeling(255)).mode(Mode::Not),
        ]
    }

    #[test]
    fn constructors_equal_the_literals() {
        for f in frames() {
            let c = Claim::from_frame(&f);
            assert_eq!(Intent::tell(PersonId(8), &c), Intent::Tell { to: PersonId(8), claim: f });
            assert_eq!(Intent::warn(&c), Intent::Warn { claim: f });
            assert_eq!(Intent::ask(PersonId(7), &c), Intent::Ask { of: PersonId(7), claim: f });
            assert_eq!(Intent::post(&c), Intent::Post { claim: f });
            assert_eq!(Intent::request(&c, 9), Intent::Request { want: f, reward: 9 });
        }
    }

    #[test]
    fn claim_is_some_for_exactly_five_variants_and_its_view_is_the_field() {
        for f in frames() {
            let c = Claim::from_frame(&f);
            let carried = [Intent::tell(PersonId(1), &c), Intent::warn(&c), Intent::ask(PersonId(2), &c), Intent::post(&c), Intent::request(&c, 3)];
            for i in carried {
                assert_eq!(i.claim().map(|x| *x.view()), Some(f));
            }
            let plain = [Intent::Avoid { place: PlaceId(2), until: 4 }, Intent::Offer { to: PersonId(1), thing: Thing::Work }, Intent::Nothing];
            for i in plain {
                assert!(i.claim().is_none());
            }
        }
    }

    #[test]
    fn intent_is_still_copy_and_the_same_size() {
        fn copy<T: Copy>() {}
        copy::<Intent>();
        assert_eq!(std::mem::size_of::<Intent>(), 56);
    }

    #[test]
    fn weighing_claim_is_its_frame() {
        for f in frames() {
            let w = Weighing { who: PersonId(1), frame: f, press: [0; 5], pressure: [0; 5], vector: Vector { weight: [0; 5], bias: [0; KINDS] }, options: Vec::new(), own: false, roll: 0 };
            assert_eq!(*w.claim().view(), f);
        }
    }

    #[test]
    fn question_of_is_the_question_on_the_view() {
        for f in frames() {
            assert_eq!(*question_of(&Claim::from_frame(&f)).view(), question(&f));
        }
    }

    #[test]
    fn spelling_is_the_frame_spelling() {
        let n = Codes;
        for f in frames() {
            let c = Claim::from_frame(&f);
            assert_eq!(Intent::tell(PersonId(8), &c).spell(&n), format!("tell person8 {}", spell_frame(&f, &n)));
            assert_eq!(Intent::warn(&c).spell(&n), format!("warn kin {}", spell_frame(&f, &n)));
            assert_eq!(Intent::ask(PersonId(7), &c).spell(&n), format!("ask person7 {}", spell_frame(&question(&f), &n)));
            assert_eq!(Intent::post(&c).spell(&n), format!("post {}", spell_frame(&f, &n)));
            assert_eq!(Intent::request(&c, 9).spell(&n), format!("request {} reward:9", spell_frame(&f, &n)));
        }
    }
}
