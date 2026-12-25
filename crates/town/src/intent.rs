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
use world::{Gist, Namer, Stuff};

use crate::drive::{Drive, Vector};

/// How many kinds of intent there are.
pub const KINDS: usize = 8;
/// A second intent from the same frame is formed only from this score up.
const SECOND: u8 = 45;
/// The score of doing nothing, before the person's lean.
const IDLE: i32 = 22;

/// One intent, with everything needed to carry it out.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Intent {
    /// Seek out one person and tell them the frame.
    Tell { to: PersonId, claim: Claim },
    /// Seek out one's own people (household and closest friends) and tell each of them.
    Warn { claim: Claim },
    /// Keep away from a place until the end of a day.
    Avoid { place: PlaceId, until: u32 },
    /// Seek out a person who may know more and ask them; `claim` is what one holds.
    Ask { of: PersonId, claim: Claim },
    /// Go to the board and post the frame as a warning or a notice.
    Post { claim: Claim },
    /// Go to the board and post a wish, with a reward in coins.
    Request { want: Claim, reward: u16 },
    /// Seek out a person and offer them help, work or goods.
    Offer { to: PersonId, thing: Stuff },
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

fn thing_word(t: Stuff, n: &dyn Namer) -> String {
    match t {
        Stuff::Item(i) => n.item(i).split_whitespace().collect::<Vec<_>>().join("-"),
        Stuff::Coins(c) => format!("{c}-coins"),
        Stuff::Help => "help".into(),
        Stuff::Work => "work".into(),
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
        Intent::Tell { to, claim: c.clone() }
    }

    /// Warn one's own people of the claim.
    pub fn warn(c: &Claim) -> Intent {
        Intent::Warn { claim: c.clone() }
    }

    /// Ask `of` about the claim.
    pub fn ask(of: PersonId, c: &Claim) -> Intent {
        Intent::Ask { of, claim: c.clone() }
    }

    /// Post the claim on the board.
    pub fn post(c: &Claim) -> Intent {
        Intent::Post { claim: c.clone() }
    }

    /// Post a wish for `want`, with a reward in coins.
    pub fn request(want: &Claim, reward: u16) -> Intent {
        Intent::Request { want: want.clone(), reward }
    }

    /// The claim this intent carries: `Some` for `Tell`, `Warn`, `Ask`, `Post`
    /// and `Request`, whose view is the field; `None` for the rest.
    pub fn claim(&self) -> Option<&Claim> {
        match self {
            Intent::Tell { claim, .. } | Intent::Warn { claim } | Intent::Ask { claim, .. } | Intent::Post { claim } => Some(claim),
            Intent::Request { want, .. } => Some(want),
            Intent::Avoid { .. } | Intent::Offer { .. } | Intent::Nothing => None,
        }
    }

    /// The intent in one line, in the manner of the operations:
    /// `tell bram attack(...)`, `warn kin attack(...)`, `avoid p15 until:d64`,
    /// `ask bram ask(agent attack(...))`, `post attack(...)`,
    /// `request wants(edda kill(patient:boar)) reward:8`, `offer bram help`, `nothing`.
    pub fn spell(&self, n: &dyn Namer) -> String {
        let f = |c: &Claim| spell_claim(c, n);
        let who = |p: PersonId| token(&n.person(p));
        let word = self.kind().word();
        match self {
            Intent::Tell { to, claim } => format!("{word} {} {}", who(*to), f(claim)),
            Intent::Warn { claim } => format!("{word} kin {}", f(claim)),
            Intent::Avoid { place, until } => format!("{word} {} until:d{until}", n.place(*place)),
            Intent::Ask { of, claim } => format!("{word} {} {}", who(*of), spell_claim(&question_of(claim), n)),
            Intent::Post { claim } => format!("{word} {}", f(claim)),
            Intent::Request { want, reward } => format!("{word} {} reward:{reward}", f(want)),
            Intent::Offer { to, thing } => format!("{word} {} {}", who(*to), thing_word(*thing, n)),
            Intent::Nothing => word.to_string(),
        }
    }
}

/// The question one asks about a vague frame: who did it when the doer is
/// not known exactly, else where, else whether it is so.
pub fn question(f: &Gist) -> Gist {
    use world::{Stance, Who, Facet, Site};
    let role = if !matches!(f.agent, Who::Person(_) | Who::Beast(_)) {
        Some(Facet::Agent)
    } else if !matches!(f.place, Site::At(_) | Site::Near(_) | Site::Wild(_)) && f.takes(Facet::Place) {
        Some(Facet::Place)
    } else {
        None
    };
    match role {
        Some(Facet::Agent) => Gist { agent: Who::Unknown, mode: Stance::Asks(Facet::Agent), ..*f },
        Some(r) => Gist { place: Site::Unknown, mode: Stance::Asks(r), ..*f },
        None => f.mode(Stance::AsksIf),
    }
}

/// `question` on a claim: one function, in `claims.rs`.
pub use crate::claims::question_of;

/// What a mind weighs when a frame reaches it: the frame, how hard it presses
/// on each drive, how hard each drive presses now, the person's own vector,
/// the intents that fit with their exact fields, and a seeded draw.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Weighing {
    pub who: PersonId,
    pub claim: Claim,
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

/// An intent chosen, with its score (0 to 100) and the drive that weighed most in it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Choice {
    pub intent: Intent,
    pub score: u8,
    pub drive: Drive,
}

/// A mind that turns a weighing into intents: the best one, and at most one
/// more of another kind (two more when the frame is about the person or their
/// own) when it scores high enough. `Nothing` is never chosen beside another.
pub trait Will: Send {
    fn choose(&mut self, w: &Weighing) -> Vec<Choice>;
    /// Stable policy identity for replay admission; unversioned adapters can
    /// still produce diagnostic records but cannot pass replay admission.
    fn version(&self) -> Option<&'static str> { None }
    /// A copy of this will, for the copy of a town.
    fn boxed(&self) -> Box<dyn Will>;
}

impl Clone for Box<dyn Will> {
    fn clone(&self) -> Self {
        self.boxed()
    }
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
    fn boxed(&self) -> Box<dyn Will> { Box::new(*self) }
    fn choose(&mut self, w: &Weighing) -> Vec<Choice> {
        let mut scored: Vec<Choice> = w
            .options
            .iter()
            .enumerate()
            .map(|(k, i)| {
                let (score, drive) = Rules::score(w, i, k);
                Choice { intent: i.clone(), score, drive }
            })
            .collect();
        scored.sort_by(|a, b| b.score.cmp(&a.score).then(a.intent.kind().cmp(&b.intent.kind())));
        let Some(first) = scored.first().cloned() else { return Vec::new() };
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
    use world::{Stance, Who, Facet, Moment, Site};

    /// The codes of the names the spelling uses (as the pin's).
    struct Codes;

    impl Namer for Codes {
        fn person(&self, p: PersonId) -> String { format!("person{}", p.0) }
        fn place(&self, p: PlaceId) -> String { format!("place{}", p.0) }
        fn kind(&self, k: u8) -> String { format!("kind{k}") }
        fn beast(&self, b: u8) -> String { format!("beast{b}") }
        fn item(&self, i: u8) -> String { format!("item{i}") }
        fn feeling(&self, f: u8) -> String { format!("feeling{f}") }
    }

    /// Frames full and vague: a filled claim, a question's blanks, unknown doers.
    /// A reading as its message gives it back (what a claim holds: nothing in a facet the concept
    /// does not take, nothing in the facet a question asks).
    fn norm(g: Gist) -> Gist {
        Gist::of(&g.message()).unwrap_or(g)
    }

    fn frames() -> Vec<Gist> {
        let all = vec![
            Gist::new("Kill").agent(Who::Person(PersonId(77))).patient(Who::Beast(3)).thing(Stuff::Coins(65535)).at(Site::Near(PlaceId(9))).on(Moment::About(u32::MAX)).mode(Stance::Asks(Facet::Agent)),
            Gist::new("Give").agent(Who::Person(PersonId(5))).patient(Who::Person(PersonId(6))).thing(Stuff::Work),
            Gist::new("Attack").agent(Who::Unknown).patient(Who::SomeBeast).at(Site::Unknown),
            Gist::new("Kill").agent(Who::Someone).patient(Who::Unspecified).mode(Stance::Maybe),
            Gist::new("Steal").agent(Who::Town).patient(Who::Kind(2)).thing(Stuff::Feeling(255)).mode(Stance::Not),
        ];
        all.into_iter().map(norm).collect()
    }

    #[test]
    fn constructors_equal_the_literals() {
        for f in frames() {
            let c = Claim::from_gist(&f);
            assert_eq!(Intent::tell(PersonId(8), &c), Intent::Tell { to: PersonId(8), claim: c.clone() });
            assert_eq!(Intent::warn(&c), Intent::Warn { claim: c.clone() });
            assert_eq!(Intent::ask(PersonId(7), &c), Intent::Ask { of: PersonId(7), claim: c.clone() });
            assert_eq!(Intent::post(&c), Intent::Post { claim: c.clone() });
            assert_eq!(Intent::request(&c, 9), Intent::Request { want: c.clone(), reward: 9 });
        }
    }

    #[test]
    fn claim_is_some_for_exactly_five_variants_and_its_view_is_the_field() {
        for f in frames() {
            let c = Claim::from_gist(&f);
            let carried = [Intent::tell(PersonId(1), &c), Intent::warn(&c), Intent::ask(PersonId(2), &c), Intent::post(&c), Intent::request(&c, 3)];
            for i in carried {
                assert_eq!(i.claim().map(|x| *x.gist()), Some(f));
            }
            let plain = [Intent::Avoid { place: PlaceId(2), until: 4 }, Intent::Offer { to: PersonId(1), thing: Stuff::Work }, Intent::Nothing];
            for i in plain {
                assert!(i.claim().is_none());
            }
        }
    }

    #[test]
    fn an_intent_is_a_claim_and_a_tag() {
        // An intent holds its claim in line: no more than the claim and a tag.
        assert!(std::mem::size_of::<Intent>() <= std::mem::size_of::<Claim>() + 8);
    }

    #[test]
    fn weighing_claim_is_its_frame() {
        for f in frames() {
            let w = Weighing { who: PersonId(1), claim: Claim::from_gist(&f), press: [0; 5], pressure: [0; 5], vector: Vector { weight: [0; 5], bias: [0; KINDS] }, options: Vec::new(), own: false, roll: 0 };
            assert_eq!(*w.claim.gist(), f);
        }
    }

    #[test]
    fn question_of_is_the_question_on_the_view() {
        for f in frames() {
            assert_eq!(*question_of(&Claim::from_gist(&f)).gist(), norm(question(&f)));
        }
    }

    #[test]
    fn spelling_is_the_frame_spelling() {
        let n = Codes;
        for f in frames() {
            let c = Claim::from_gist(&f);
            assert_eq!(Intent::tell(PersonId(8), &c).spell(&n), format!("tell person8 {}", spell_frame(&f, &n)));
            assert_eq!(Intent::warn(&c).spell(&n), format!("warn kin {}", spell_frame(&f, &n)));
            assert_eq!(Intent::ask(PersonId(7), &c).spell(&n), format!("ask person7 {}", spell_frame(&norm(question(&f)), &n)));
            assert_eq!(Intent::post(&c).spell(&n), format!("post {}", spell_frame(&f, &n)));
            assert_eq!(Intent::request(&c, 9).spell(&n), format!("request {} reward:9", spell_frame(&f, &n)));
        }
    }
}
