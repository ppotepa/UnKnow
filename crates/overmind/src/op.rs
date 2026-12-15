//! The instruction set: fifteen operations, each with one exact effect and no free text.

use know::claim::Claim;
use kernel::PersonId;
use lingua::mcl::{Manner, Message, Node, Operation, Register};
use lingua::mcl::Ent;
use crate::spell::{token, COMPASS};
use talk::{Act, Tone};
use world::items::Item;
use world::{Frame, Mode, Names, Ref, Skill, Thing, When, Where};

/// One part of how a person stands toward another.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Bond {
    Familiarity,
    Liking,
    Trust,
}

/// One part of tension.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Strand {
    Anxiety,
    Irritability,
    Suspicion,
}

/// One operation. Amounts are in points: relation points from -100 to 100,
/// percent for tension, confidence and rumour strength.
#[derive(Clone, PartialEq, Eq)]
pub enum Op {
    /// The deciding mind answers with an act, a tone and perhaps a topic. `SAY tell warm steal(...)`
    Say { act: Act, tone: Tone, topic: Option<Claim> },
    /// `from` states a frame to `to`, who takes it as `know::Minds::tell` decides. `TELL edda you steal(...)`
    Tell { from: PersonId, to: PersonId, claim: Claim },
    /// Moves the confidence of a belief already held. `BELIEVE edda steal(...) -15`
    Believe { who: PersonId, claim: Claim, by: i8 },
    /// Moves one part of a relation. `REL edda you trust +6`
    Relate { from: PersonId, to: PersonId, bond: Bond, by: i8 },
    /// Moves one part of a person's tension. `TENSE edda irritability +4`
    Tense { who: PersonId, strand: Strand, by: i8 },
    /// Moves the strength of a frame in the town's talk. `RUMOUR steal(...) +6`
    Rumour { claim: Claim, by: i8 },
    /// A person stores what they just saw or underwent. `REMEMBER edda insult(agent:you patient:edda place:at(p2) time:d0)`
    Remember { who: PersonId, claim: Claim },
    /// The deciding mind ends the talk. `END`
    End,
    /// Moves `n` of an item from one holder to another. `GIVE edda you bread 1`
    Give { from: PersonId, to: PersonId, item: Item, n: u16 },
    /// Moves coins from one purse to another. `PAY you edda 5`
    Pay { from: PersonId, to: PersonId, n: u32 },
    /// A person uses an item: eats or drinks it, wields it or wears it. `USE you draught`
    Use { who: PersonId, item: Item },
    /// A person used a skill well and moves toward growing it. `PRACTISE you charm`
    Practise { who: PersonId, skill: Skill },
    /// A person loses health, as from a beast's tusk. `WOUND you 12`
    Wound { who: PersonId, by: u8 },
    /// A person takes `n` of an item from the land, as from a beast they killed. `TAKE you meat 4`
    Take { who: PersonId, item: Item, n: u16 },
    /// A person puts `n` of an item into the town's common store. `STORE you meat 2`
    Store { from: PersonId, item: Item, n: u16 },
}

/// A claim shown as its view, so that an operation prints as it did when it held a frame: the
/// text of a report, and the hashes that take it, do not move (lingua.md 13.9, step 4L1d).
pub(crate) struct Shown<'a>(pub(crate) &'a Claim);

impl std::fmt::Debug for Shown<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(self.0.view(), f)
    }
}

impl std::fmt::Debug for Op {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Op::Say { act, tone, topic } => f.debug_struct("Say").field("act", act).field("tone", tone).field("topic", &topic.as_ref().map(Shown)).finish(),
            Op::Tell { from, to, claim } => f.debug_struct("Tell").field("from", from).field("to", to).field("claim", &Shown(claim)).finish(),
            Op::Believe { who, claim, by } => f.debug_struct("Believe").field("who", who).field("claim", &Shown(claim)).field("by", by).finish(),
            Op::Relate { from, to, bond, by } => f.debug_struct("Relate").field("from", from).field("to", to).field("bond", bond).field("by", by).finish(),
            Op::Tense { who, strand, by } => f.debug_struct("Tense").field("who", who).field("strand", strand).field("by", by).finish(),
            Op::Rumour { claim, by } => f.debug_struct("Rumour").field("claim", &Shown(claim)).field("by", by).finish(),
            Op::Remember { who, claim } => f.debug_struct("Remember").field("who", who).field("claim", &Shown(claim)).finish(),
            Op::End => f.write_str("End"),
            Op::Give { from, to, item, n } => f.debug_struct("Give").field("from", from).field("to", to).field("item", item).field("n", n).finish(),
            Op::Pay { from, to, n } => f.debug_struct("Pay").field("from", from).field("to", to).field("n", n).finish(),
            Op::Use { who, item } => f.debug_struct("Use").field("who", who).field("item", item).finish(),
            Op::Practise { who, skill } => f.debug_struct("Practise").field("who", who).field("skill", skill).finish(),
            Op::Wound { who, by } => f.debug_struct("Wound").field("who", who).field("by", by).finish(),
            Op::Take { who, item, n } => f.debug_struct("Take").field("who", who).field("item", item).field("n", n).finish(),
            Op::Store { from, item, n } => f.debug_struct("Store").field("from", from).field("item", item).field("n", n).finish(),
        }
    }
}

/// An item in one short token.
pub fn item_word(i: Item) -> &'static str {
    match i {
        Item::Knife => "knife",
        Item::Spear => "spear",
        Item::Bow => "bow",
        Item::Jerkin => "jerkin",
        Item::Coat => "coat",
        Item::Draught => "draught",
        Item::Tonic => "tonic",
        Item::Bread => "bread",
        Item::Meat => "meat",
        Item::Hide => "hide",
    }
}

fn skill_word(s: Skill) -> &'static str {
    match s {
        Skill::Read => "read",
        Skill::Speak => "speak",
        Skill::Charm => "charm",
        Skill::Guile => "guile",
        Skill::Grit => "grit",
        Skill::Lore => "lore",
    }
}

pub(crate) fn act_word(a: Act) -> String {
    a.name().replace(' ', "-")
}

fn tone_word(t: Tone) -> &'static str {
    match t {
        Tone::Plain => "plain",
        Tone::Warm => "warm",
        Tone::Firm => "firm",
        Tone::Sly => "sly",
    }
}

fn spell_ref(r: Ref, n: &dyn Names) -> String {
    match r {
        Ref::Unknown => "unknown".into(),
        Ref::Someone => "someone".into(),
        Ref::SomeBeast => "some-beast".into(),
        Ref::Unspecified => "unspecified".into(),
        Ref::Kind(k) => format!("a-{}", token(&n.kind(k))),
        Ref::Person(p) => token(&n.person(p)),
        Ref::Beast(b) => token(&n.beast(b)),
        Ref::Town => "town".into(),
    }
}

fn spell_thing(t: Thing, n: &dyn Names) -> String {
    match t {
        Thing::None => "none".into(),
        Thing::Item(i) => token(&n.item(i)),
        Thing::Coins(c) => format!("{c}-coins"),
        Thing::Fields => "fields".into(),
        Thing::Stores => "stores".into(),
        Thing::Help => "help".into(),
        Thing::Work => "work".into(),
        Thing::Feeling(f) => token(&n.feeling(f)),
    }
}

fn spell_where(w: Where, n: &dyn Names) -> String {
    match w {
        Where::Unknown => "unknown".into(),
        Where::Outside => "outside".into(),
        Where::InTown => "intown".into(),
        Where::Wild(d) => format!("wild-{}", COMPASS[usize::from(d % 8)]),
        Where::Near(p) => format!("near({})", token(&n.place(p))),
        Where::At(p) => format!("at({})", token(&n.place(p))),
    }
}

fn spell_when(t: When) -> String {
    match t {
        When::Unknown => "unknown".into(),
        When::LongAgo => "longago".into(),
        When::Lately => "lately".into(),
        When::About(d) => format!("about(d{d})"),
        When::Day(d) => format!("d{d}"),
    }
}

/// A frame in the project's context language, with names in place of ids:
/// `kill(agent:you patient:boar place:at(p4) time:d60)`. Roles that say
/// nothing are left out; a mode other than fact wraps the frame, as in
/// `not(...)`, `maybe(...)`, `wants(edda kill(...))`, `ask(agent attack(...))`.
pub fn spell_frame(f: &Frame, n: &dyn Names) -> String {
    spell_view(f, n)
}

/// A claim spelled with names, read from its message: the text `spell_frame` gives its frame
/// (equal over the whole set of `tests/spell_diff.rs`).
pub fn spell_claim(c: &Claim, n: &dyn Names) -> String {
    if c.exact() {
        crate::spell::spell_message(c.message(), n)
    } else {
        // A question that names the role it asks and also fills it: the message cannot hold the
        // value, the view does; this goes with the view at 4L1h.
        spell_view(c.view(), n)
    }
}

fn spell_view(f: &Frame, n: &dyn Names) -> String {
    let mut args: Vec<String> = Vec::new();
    if f.agent != Ref::Unknown {
        args.push(format!("agent:{}", spell_ref(f.agent, n)));
    }
    if f.patient != Ref::Unknown {
        args.push(format!("patient:{}", spell_ref(f.patient, n)));
    }
    if f.thing != Thing::None {
        args.push(format!("thing:{}", spell_thing(f.thing, n)));
    }
    if f.place != Where::Unknown {
        args.push(format!("place:{}", spell_where(f.place, n)));
    }
    if f.time != When::Unknown {
        args.push(format!("time:{}", spell_when(f.time)));
    }
    let body = format!("{}({})", f.verb.name(), args.join(" "));
    match f.mode {
        Mode::Fact => body,
        Mode::Not => format!("not({body})"),
        Mode::Maybe => format!("maybe({body})"),
        Mode::Wants(r) => format!("wants({} {body})", spell_ref(r, n)),
        Mode::Asks(role) => format!("ask({} {body})", role.name()),
        Mode::AsksIf => format!("askif({body})"),
    }
}

impl Bond {
    pub fn word(self) -> &'static str {
        match self {
            Bond::Familiarity => "familiarity",
            Bond::Liking => "liking",
            Bond::Trust => "trust",
        }
    }
}

impl Strand {
    pub fn word(self) -> &'static str {
        match self {
            Strand::Anxiety => "anxiety",
            Strand::Irritability => "irritability",
            Strand::Suspicion => "suspicion",
        }
    }
}

impl Op {
    /// `Say`, its topic stored as the claim's view.
    pub fn say(act: Act, tone: Tone, topic: Option<&Claim>) -> Op {
        Op::Say { act, tone, topic: topic.cloned() }
    }

    pub fn tell(from: PersonId, to: PersonId, claim: &Claim) -> Op {
        Op::Tell { from, to, claim: claim.clone() }
    }

    pub fn believe(who: PersonId, claim: &Claim, by: i8) -> Op {
        Op::Believe { who, claim: claim.clone(), by }
    }

    pub fn rumour(claim: &Claim, by: i8) -> Op {
        Op::Rumour { claim: claim.clone(), by }
    }

    pub fn remember(who: PersonId, claim: &Claim) -> Op {
        Op::Remember { who, claim: claim.clone() }
    }

    /// The claim of `Tell`, `Believe`, `Rumour` and `Remember`; the topic of `Say`.
    pub fn claim(&self) -> Option<Claim> {
        match self {
            Op::Say { topic, .. } => topic.clone(),
            Op::Tell { claim, .. } | Op::Believe { claim, .. } | Op::Rumour { claim, .. } | Op::Remember { claim, .. } => {
                Some(claim.clone())
            }
            _ => None,
        }
    }

    /// The same, borrowed.
    pub fn claim_ref(&self) -> Option<&Claim> {
        match self {
            Op::Say { topic, .. } => topic.as_ref(),
            Op::Tell { claim, .. } | Op::Believe { claim, .. } | Op::Rumour { claim, .. } | Op::Remember { claim, .. } => Some(claim),
            _ => None,
        }
    }

    /// The twin of `Say` in the answer of lingua.md 7.4 (13.6, step 3S7e): the act through
    /// `talk::Act::mcl`, the tone as the register (`Plain` and `Sly` to `Plain`, `Warm` to `Warm`,
    /// `Firm` to `Curt`), the topic as the message's proposition (none: an entity `unknown`, a
    /// message with nothing to say). `None` for an operation that is not `Say`, and for the act
    /// `Give`, which is an operation and not an act. The delay is 0.
    pub fn say_operation(&self, to: Option<u8>) -> Option<Operation> {
        let Op::Say { act, tone, topic } = self else { return None };
        let (mcl_act, certainty) = act.mcl(topic.as_ref())?;
        let mut message = match topic {
            Some(c) => c.message().clone(),
            None => Message {
                act: mcl_act,
                speaker: Ent::Speaker,
                addressee: Ent::Addressee,
                certainty,
                source: lingua::mcl::Source::None,
                nodes: vec![Node::En(Ent::Unknown)],
                names: Vec::new(),
            },
        };
        message.act = mcl_act;
        if certainty != lingua::mcl::Certainty::Sure {
            message.certainty = certainty;
        }
        let register = match tone {
            Tone::Plain | Tone::Sly => Register::Plain,
            Tone::Warm => Register::Warm,
            Tone::Firm => Register::Curt,
        };
        Some(Operation::Say {
            to,
            message: message.canonical(),
            manner: Manner { register, brevity: 0, broken: false, cut_off: false },
            delay: 0,
        })
    }

    /// The reverse of [`Op::say_operation`], for the record of 3S9: the first act of
    /// `talk::Act::ALL` that maps to the message's act and certainty (so `Vouch` comes back as
    /// `Tell`), the tone from the register (`Polite` as `Plain`), the topic from the proposition.
    /// `None` for an operation that is not `Say`, or whose message no act of the old talk says.
    pub fn from_say_operation(op: &Operation) -> Option<Op> {
        let Operation::Say { message, manner, .. } = op else { return None };
        let claim = match message.nodes.first() {
            Some(Node::En(_)) => None,
            _ => {
                // The frame reads only an Assert, an AskIf or an AskWh: the act of the old talk
                // is found below from the message's own act, so the proposition is read as one.
                let mut m = message.clone();
                let asked = m.nodes.iter().any(|n| matches!(n, Node::En(Ent::Asked)));
                if asked {
                    m.act = lingua::mcl::Act::AskWh;
                } else if m.act != lingua::mcl::Act::AskIf {
                    m.act = lingua::mcl::Act::Assert;
                }
                if m.certainty != lingua::mcl::Certainty::Guess {
                    m.certainty = lingua::mcl::Certainty::Sure;
                }
                Some(Claim::try_from_message(&m).ok()?)
            }
        };
        let guess = message.certainty == lingua::mcl::Certainty::Guess;
        let act = Act::ALL.iter().copied().find(|a| {
            a.mcl(claim.as_ref()).is_some_and(|(act, c)| {
                act == message.act && (c == message.certainty || (guess && c == lingua::mcl::Certainty::Sure))
            })
        })?;
        let tone = match manner.register {
            Register::Plain | Register::Polite => Tone::Plain,
            Register::Warm => Tone::Warm,
            Register::Curt => Tone::Firm,
        };
        Some(Op::Say { act, tone, topic: claim })
    }

    /// The record of a `Say` for the chronicle and the run's record (packet 3S9): the operation of
    /// the answer (`to`, the manner, the message's canonical bytes) and, beside it, the `Say` as it
    /// was, which the reverse of [`Op::say_operation`] cannot give back: `Vouch` and `AskToJoin`
    /// (they say what `Tell` and `Invite` say), `Sly` (it is `Plain` in the register), and a `Maybe`
    /// frame under `DontKnow` (the certainty takes its place). `None` for an operation that is not
    /// `Say`, and for one whose message is not valid.
    pub fn say_record(&self, to: Option<u8>) -> Option<String> {
        let Some(Operation::Say { to, message, manner, delay }) = self.say_operation(to) else { return None };
        message.validate().ok()?;
        let hex: String = message.to_bytes().iter().map(|b| format!("{b:02x}")).collect();
        let to = to.map_or("-".to_string(), |t| t.to_string());
        Some(format!("SAY-1|{}|{to}|{},{},{},{},{delay}|{hex}", crate::record::raw_op(self), manner.register as u8, manner.brevity, u8::from(manner.broken), u8::from(manner.cut_off)))
    }

    /// Reads [`Op::say_record`]: the `Say` as it was and the operation of the answer. Strict: it is
    /// `None` unless the operation is exactly what the `Say` gives and the text is the canonical one.
    pub fn read_say_record(text: &str) -> Option<(Op, Operation)> {
        let p: Vec<&str> = text.split('|').collect();
        let ["SAY-1", op, to, _, hex] = p.as_slice() else { return None };
        let op = crate::replay::parse_op(op)?;
        let to = if *to == "-" { None } else { Some(to.parse::<u8>().ok()?) };
        if hex.len() % 2 != 0 || !hex.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
            return None;
        }
        let bytes: Vec<u8> = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).ok()).collect::<Option<_>>()?;
        let message = Message::from_bytes(&bytes).ok()?;
        let answer = op.say_operation(to)?;
        let Operation::Say { message: expected, .. } = &answer else { return None };
        (*expected == message && op.say_record(to).as_deref() == Some(text)).then_some((op, answer))
    }

    /// The one-line spelling for the log, with names from `n`.
    pub fn spell(&self, n: &dyn Names) -> String {
        let name = |p: PersonId| token(&n.person(p));
        match self {
            Op::Say { act, tone, topic } => {
                let topic = topic.as_ref().map_or(String::new(), |c| format!(" {}", spell_claim(c, n)));
                format!("SAY {} {}{}", act_word(*act), tone_word(*tone), topic)
            }
            Op::Tell { from, to, claim } => format!("TELL {} {} {}", name(*from), name(*to), spell_claim(claim, n)),
            Op::Believe { who, claim, by } => format!("BELIEVE {} {} {:+}", name(*who), spell_claim(claim, n), by),
            Op::Relate { from, to, bond, by } => format!("REL {} {} {} {:+}", name(*from), name(*to), bond.word(), by),
            Op::Tense { who, strand, by } => format!("TENSE {} {} {:+}", name(*who), strand.word(), by),
            Op::Rumour { claim, by } => format!("RUMOUR {} {:+}", spell_claim(claim, n), by),
            Op::Remember { who, claim } => format!("REMEMBER {} {}", name(*who), spell_claim(claim, n)),
            Op::End => "END".to_string(),
            Op::Give { from, to, item, n } => format!("GIVE {} {} {} {}", name(*from), name(*to), item_word(*item), n),
            Op::Pay { from, to, n } => format!("PAY {} {} {}", name(*from), name(*to), n),
            Op::Use { who, item } => format!("USE {} {}", name(*who), item_word(*item)),
            Op::Practise { who, skill } => format!("PRACTISE {} {}", name(*who), skill_word(*skill)),
            Op::Wound { who, by } => format!("WOUND {} {}", name(*who), by),
            Op::Take { who, item, n } => format!("TAKE {} {} {}", name(*who), item_word(*item), n),
            Op::Store { from, item, n } => format!("STORE {} {} {}", name(*from), item_word(*item), n),
        }
    }
}

#[cfg(test)]
mod say_twin_tests {
    use super::*;
    use world::Verb;

    const TONES: [Tone; 4] = [Tone::Plain, Tone::Warm, Tone::Firm, Tone::Sly];

    fn topics() -> Vec<Option<Claim>> {
        let mut asks = Frame::new(Verb::Steal);
        asks.mode = Mode::Asks(world::Role::Agent);
        let mut maybe = Frame::new(Verb::Steal);
        maybe.mode = Mode::Maybe;
        vec![None, Some(Claim::from_frame(&Frame::new(Verb::Steal))), Some(Claim::from_frame(&asks)), Some(Claim::from_frame(&maybe))]
    }

    #[test]
    fn say_operation_is_total_over_acts_and_tones() {
        for act in Act::ALL {
            for tone in TONES {
                for topic in topics() {
                    let op = Op::Say { act, tone, topic: topic.clone() };
                    let out = op.say_operation(Some(3));
                    if act == Act::Give {
                        assert!(out.is_none());
                        continue;
                    }
                    let Some(Operation::Say { to, message, manner, delay }) = out else { panic!("{act:?} {tone:?}") };
                    assert_eq!((to, delay, manner.brevity, manner.broken, manner.cut_off), (Some(3), 0, 0, false, false));
                    let want = match tone {
                        Tone::Plain | Tone::Sly => Register::Plain,
                        Tone::Warm => Register::Warm,
                        Tone::Firm => Register::Curt,
                    };
                    assert_eq!(manner.register, want);
                    assert_eq!(message.speaker, Ent::Speaker);
                    assert_eq!(message.addressee, Ent::Addressee);
                    // A question word belongs to a question: the one invalid pair is the others' with it.
                    let asks = matches!(&topic, Some(c) if matches!(c.view().mode, Mode::Asks(_)));
                    // (an `Ask` with no topic is an AskWh with nothing asked: not valid, and said so.)
                    if (!asks && !(act == Act::Ask && topic.is_none())) || (asks && act == Act::Ask) {
                        assert_eq!(message.validate(), Ok(()), "{act:?} {topic:?}");
                    }
                }
            }
        }
        assert!(Op::End.say_operation(None).is_none());
    }

    /// What the reverse of `say_operation` loses, the record keeps beside the operation (3S9).
    #[test]
    fn the_record_keeps_what_say_operation_loses() {
        let mut lost = 0;
        let mut kept = 0;
        for act in Act::ALL {
            for tone in TONES {
                for topic in topics() {
                    let op = Op::Say { act, tone, topic: topic.clone() };
                    let Some(text) = op.say_record(Some(2)) else { continue };
                    let (back, answer) = Op::read_say_record(&text).unwrap_or_else(|| panic!("{act:?} {tone:?} {topic:?}"));
                    assert_eq!(back, op, "the record gives the Say as it was");
                    assert_eq!(Some(answer.clone()), op.say_operation(Some(2)));
                    kept += 1;
                    if Op::from_say_operation(&answer).as_ref() != Some(&op) {
                        lost += 1;
                    }
                }
            }
        }
        assert!(kept > 100 && lost > 0, "{kept} {lost}");
        // The four things the reverse loses: each is back from the record.
        let maybe = topics()[3].clone();
        for op in [Op::Say { act: Act::Vouch, tone: Tone::Plain, topic: topics()[1].clone() }, Op::Say { act: Act::AskToJoin, tone: Tone::Plain, topic: None }, Op::Say { act: Act::Tell, tone: Tone::Sly, topic: topics()[1].clone() }, Op::Say { act: Act::DontKnow, tone: Tone::Plain, topic: maybe }] {
            let text = op.say_record(None).unwrap_or_else(|| panic!("{op:?}"));
            let (back, answer) = Op::read_say_record(&text).unwrap();
            assert_eq!(back, op);
            assert_ne!(Op::from_say_operation(&answer).as_ref(), Some(&op), "{op:?} is lost by the reverse");
        }
        // Another operation, a changed tone and a changed message are refused.
        assert!(Op::End.say_record(None).is_none());
        let text = Op::Say { act: Act::Greet, tone: Tone::Sly, topic: None }.say_record(None).unwrap();
        assert!(Op::read_say_record(&text.replacen("SAY-1", "SAY-2", 1)).is_none());
        assert!(Op::read_say_record(&text.replacen(",3,", ",2,", 1)).is_none());
    }

    #[test]
    fn say_operation_round_trips() {
        for act in Act::ALL {
            // Vouch says what Tell says, and Ask-to-join what Invite says: the first of them comes back.
            if matches!(act, Act::Give | Act::Vouch | Act::AskToJoin) {
                continue;
            }
            for tone in [Tone::Plain, Tone::Warm, Tone::Firm] {
                for topic in topics() {
                    let op = Op::Say { act, tone, topic: topic.clone() };
                    let Some(said) = op.say_operation(None) else { panic!("{act:?}") };
                    if matches!(&said, Operation::Say { message, .. } if message.validate().is_err()) {
                        continue;
                    }
                    // An `Ask` about a statement is the question whether it holds: it comes back as `AsksIf`.
                    if act == Act::Ask && matches!(&topic, Some(c) if !matches!(c.view().mode, Mode::Asks(_))) {
                        continue;
                    }
                    // `DontKnow` puts its certainty over the frame's `Maybe`: the mode is lost.
                    if act == Act::DontKnow && matches!(&topic, Some(c) if c.view().mode == Mode::Maybe) {
                        continue;
                    }
                    let back = Op::from_say_operation(&said);
                    assert_eq!(back, Some(op), "{act:?} {tone:?} {topic:?}");
                }
            }
        }
    }
}
