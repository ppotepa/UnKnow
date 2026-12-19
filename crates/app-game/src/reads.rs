//! What the game reads off a claim (docs/lingua.md 13.5, 13.9: step 4L1f). A claim is a message;
//! each reader looks at the message's event once and builds nothing. A rule of the game over
//! events and roles lives here and nowhere else in `app-game` and `app-headless`; no other file
//! reads a claim's nodes, and none names the frame (the scan in `claims.rs`).
//!
//! The event of a claim is its root, or the second argument of a root `Wants` (the holder is the
//! first). Which role holds "the one it was done to" and "the thing" depends on the concept, as
//! the legend's signatures give them (`patient_role`, `thing_role`); the tables of codes that ride
//! in descriptions (animals, feelings) are those of `lingua::mcl::frame_conv`.
//!
//! Both `app-game` and `app-headless` include this file, so it names nothing of either crate.

// A reader has no caller in some of the programs that include this file.
#![allow(dead_code)]

use kernel::PersonId;
use know::claim::Claim;
use lingua::mcl::{legend, Act, Certainty, Ent, Message, Node, NodeId, Role};
use world::Feeling;

/// The animals, by their code.
const ANIMALS: [&str; 4] = ["Boar", "Squirrel", "Deer", "Wolf"];
/// The feelings, by their code.
const FEELINGS: [&str; 16] = [
    "Joy", "Relief", "Hope", "Gratitude", "Pride", "Fear", "Anxiety", "Suspicion", "Surprise", "Sadness",
    "Frustration", "Anger", "Shame", "Guilt", "Interest", "Boredom",
];

/// The role that holds the one an event is done to, by the event's concept.
fn patient_role(concept: &str) -> Option<Role> {
    match concept {
        "Attack" | "Hunt" | "Insult" | "Quarrel" | "Kill" | "Frighten" | "Feel" => Some(Role::Patient),
        "Flee" | "Steal" | "Borrow" => Some(Role::Source),
        "Give" | "Offer" | "Aid" | "Lie" | "BreakPromise" | "Owe" => Some(Role::Recipient),
        _ => None,
    }
}

/// The role that holds the thing an event is about, by the event's concept.
fn thing_role(concept: &str) -> Option<Role> {
    match concept {
        "Steal" | "Give" | "Offer" | "Owe" | "Ruin" | "Need" | "Look" | "Find" | "Borrow" => Some(Role::Theme),
        "Feel" => Some(Role::Quality),
        _ => None,
    }
}

/// A claim's event, read once.
struct Read<'a> {
    m: &'a Message,
    concept: &'static str,
    roles: &'a [(Role, NodeId)],
    negative: bool,
    /// The node of the one who wishes it, when the claim is a wish.
    wish: Option<&'a Node>,
}

impl<'a> Read<'a> {
    fn of(c: &'a Claim) -> Option<Read<'a>> {
        let m = c.message();
        let (ev, wish) = match m.nodes.first()? {
            Node::Ev { .. } => (m.nodes.first()?, None),
            Node::Op { op: lingua::mcl::Op::Wants, args } if args.len() == 2 => (m.nodes.get(args[1].0 as usize)?, m.nodes.get(args[0].0 as usize)),
            _ => return None,
        };
        let Node::Ev { concept, roles, attrs } = ev else { return None };
        Some(Read { m, concept: legend::name_of(*concept), roles, negative: attrs.negative, wish })
    }

    fn node(&self, role: Role) -> Option<&'a Node> {
        let (_, id) = self.roles.iter().find(|(r, _)| *r == role)?;
        self.m.nodes.get(id.0 as usize)
    }

    /// The node of the one it was done to.
    fn patient(&self) -> Option<&'a Node> {
        self.node(patient_role(self.concept)?)
    }

    /// The node of the thing.
    fn thing(&self) -> Option<&'a Node> {
        self.node(thing_role(self.concept)?)
    }

    /// Asserted, sure, not denied and not a wish.
    fn fact(&self) -> bool {
        self.m.act == Act::Assert && self.m.certainty == Certainty::Sure && !self.negative && self.wish.is_none()
    }

    /// The exact day the claim names.
    fn day(&self) -> Option<u32> {
        match self.node(Role::Time)? {
            Node::Nu { n, coins: false } => Some(*n),
            _ => None,
        }
    }
}

/// The person a node names, if it names one.
fn person(n: Option<&Node>) -> Option<PersonId> {
    match n? {
        Node::En(Ent::Person(p)) => Some(PersonId(*p)),
        _ => None,
    }
}

/// The beast a node names by its code (a vague beast has none).
fn beast(n: Option<&Node>) -> Option<u8> {
    let Node::En(Ent::Desc { concept, count, qualities, of: None, .. }) = n? else { return None };
    if !qualities.is_empty() {
        return None;
    }
    let name = legend::name_of(*concept);
    match count {
        None => ANIMALS.iter().position(|a| *a == name).map(|i| i as u8),
        Some(k) if name == "Boar" && usize::from(*k) >= ANIMALS.len() => u8::try_from(*k).ok(),
        _ => None,
    }
}

/// The people a claim is about: its agent, the one it was done to and the one who wants it.
pub(crate) fn persons_of(c: &Claim) -> Vec<PersonId> {
    let Some(r) = Read::of(c) else { return Vec::new() };
    [r.node(Role::Agent), r.patient(), r.wish].into_iter().filter_map(person).collect()
}

/// How loud a deed is when overheard: 1 for a warning, -1 for a confidence, 0 otherwise.
pub(crate) fn loudness(c: &Claim) -> i32 {
    match Read::of(c).map(|r| r.concept) {
        Some("Attack" | "Kill" | "Flee" | "Frighten" | "Ruin" | "Quarrel" | "Insult" | "Aid") => 1,
        Some("Feel" | "Owe" | "Steal" | "Lie" | "BreakPromise" | "Trespass") => -1,
        _ => 0,
    }
}

/// The person who did it, if named.
pub(crate) fn doer(c: &Claim) -> Option<PersonId> {
    person(Read::of(c)?.node(Role::Agent))
}

/// The person it was done to, if named.
pub(crate) fn done_to(c: &Claim) -> Option<PersonId> {
    person(Read::of(c)?.patient())
}

/// The person the claim is about.
pub(crate) fn subject(c: &Claim) -> Option<PersonId> {
    doer(c)
}

/// The feeling a claim holds as its thing, if it holds one.
pub(crate) fn feeling(c: &Claim) -> Option<Feeling> {
    let Node::En(Ent::Desc { concept, count, qualities, of: None, .. }) = Read::of(c)?.thing()? else { return None };
    if !qualities.is_empty() {
        return None;
    }
    let name = legend::name_of(*concept);
    let code = match count {
        None => FEELINGS.iter().position(|f| *f == name)? as u8,
        Some(k) if name == "Joy" && usize::from(*k) >= FEELINGS.len() => u8::try_from(*k).ok()?,
        _ => return None,
    };
    Some(Feeling::from_code(code))
}

/// A feeling of one person toward another.
pub(crate) fn is_feeling(c: &Claim) -> bool {
    Read::of(c).is_some_and(|r| r.concept == "Feel") && feeling(c).is_some()
}

/// A deed done to someone or something, held as so: a grave event, a fact, with a patient named.
pub(crate) fn is_deed(c: &Claim) -> bool {
    let Some(r) = Read::of(c) else { return false };
    let grave = matches!(r.concept, "Attack" | "Aid" | "Kill" | "Steal" | "Give" | "BreakPromise" | "Lie" | "Insult");
    grave && r.fact() && matches!(r.patient(), Some(Node::En(e)) if !matches!(e, Ent::Unknown | Ent::Asked))
}

/// A debt.
pub(crate) fn owes(c: &Claim) -> bool {
    Read::of(c).is_some_and(|r| r.concept == "Owe")
}

/// A lie.
pub(crate) fn is_lie(c: &Claim) -> bool {
    Read::of(c).is_some_and(|r| r.concept == "Lie")
}

/// The claim is a wish.
pub(crate) fn wants(c: &Claim) -> bool {
    Read::of(c).is_some_and(|r| r.wish.is_some())
}

/// A feeling of `who`: a claim of a feeling, with `who` as the doer.
pub(crate) fn feeling_of(c: &Claim, who: PersonId) -> bool {
    Read::of(c).is_some_and(|r| r.concept == "Feel") && doer(c) == Some(who)
}

/// The beast of a kill or a hunt of a beast.
pub(crate) fn hunted(c: &Claim) -> Option<u8> {
    let r = Read::of(c)?;
    if matches!(r.concept, "Kill" | "Hunt") {
        beast(r.patient())
    } else {
        None
    }
}

/// A beast ruining something: a ruin whose agent is a beast of a known kind.
pub(crate) fn ruined_by_a_beast(c: &Claim) -> bool {
    Read::of(c).is_some_and(|r| r.concept == "Ruin" && beast(r.node(Role::Agent)).is_some())
}

/// True when what was seen shows a claimed kill false: the beast was seen ruining the fields on
/// the day of the claimed kill or later (a game rule over roles).
pub(crate) fn belies(seen: &Claim, said: &Claim) -> bool {
    let (Some(s), Some(d)) = (Read::of(seen), Read::of(said)) else { return false };
    let Some(b) = beast(s.node(Role::Agent)) else { return false };
    let ruin = s.concept == "Ruin" && s.fact();
    let kill = d.concept == "Kill" && beast(d.patient()) == Some(b) && d.fact();
    match (s.day(), d.day()) {
        (Some(seen), Some(day)) => ruin && kill && seen >= day,
        _ => false,
    }
}

/// The same wish, whoever wishes it: `town`'s one rule.
#[allow(unused_imports)]
pub(crate) use town::same_wish_claim as same_wish;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::claims;
    use kernel::PlaceId;
    use world::Feeling;

    const P: PersonId = PersonId(3);
    const Q: PersonId = PersonId(7);
    const PL: PlaceId = PlaceId(5);

    /// A claim from its text.
    fn c(text: &str) -> Claim {
        Claim::try_from_message(&Message::parse(&format!("mcl1 {text}")).expect("the text parses")).expect("a claim")
    }

    /// An asserted event: `Kill agent:P3 patient:boar ...`, written as roles over nodes.
    const FACT: &str = "Assert sp:speaker ad:addressee c:Sure s:None |";

    #[test]
    fn the_readers_read_a_hunt_a_gift_and_a_feeling() {
        let kill = claims::boar_kill(P, PL, 3);
        assert_eq!(persons_of(&kill), [P]);
        assert_eq!((doer(&kill), done_to(&kill), subject(&kill)), (Some(P), None, Some(P)));
        assert_eq!((loudness(&kill), hunted(&kill)), (1, Some(world::beast::BOAR)));
        assert!(is_deed(&kill) && !is_feeling(&kill) && !owes(&kill) && !is_lie(&kill) && !wants(&kill));

        let gift = claims::meat_given(P, Some(Q), PL, 4);
        assert_eq!(persons_of(&gift), [P, Q]);
        assert_eq!((doer(&gift), done_to(&gift), loudness(&gift), hunted(&gift)), (Some(P), Some(Q), 0, None));
        assert!(is_deed(&gift));
        let town_gift = claims::meat_given(P, None, PL, 4);
        assert_eq!((persons_of(&town_gift), done_to(&town_gift)), (vec![P], None));
        assert!(is_deed(&town_gift));

        let felt = claims::felt(P, Feeling::Contempt, Q);
        assert!(is_feeling(&felt) && !is_deed(&felt));
        assert_eq!((feeling(&felt), loudness(&felt)), (Some(Feeling::Contempt), -1));
        assert!(feeling_of(&felt, P) && !feeling_of(&felt, Q));
        assert_eq!((doer(&felt), done_to(&felt)), (Some(P), Some(Q)));
        assert_eq!(feeling(&kill), None);
    }

    /// The two builders that are exact questions and the grave verbs of `loudness`.
    #[test]
    fn a_question_about_a_feeling_names_both_and_is_no_feeling() {
        let ask = claims::asks_about(P, Q);
        assert!(feeling_of(&ask, P) && !feeling_of(&ask, Q));
        assert_eq!(done_to(&ask), Some(Q));
        assert!(!is_feeling(&ask) && !is_deed(&ask));
        assert_eq!(loudness(&ask), -1);

        assert_eq!(loudness(&claims::insulted(P, Q, PL, 1)), 1);
        assert_eq!(loudness(&claims::rescued(P, Q, PL, 1)), 1);
        assert!(is_deed(&claims::insulted(P, Q, PL, 1)) && is_deed(&claims::rescued(P, Q, PL, 1)));
        for kind in 0..4 {
            let incident = claims::incident_seen(kind, PL, 4);
            assert!(!is_deed(&incident), "an incident names no one it was done to (kind {kind})");
        }
    }

    #[test]
    fn a_wish_names_its_wisher_and_a_debt_and_a_lie_are_what_they_are() {
        // Someone wants a boar killed, wished by Q.
        let wish = c(&format!("{FACT} n0 Op Wants n1 n2 | n1 En P7 | n2 Ev Kill agent:n3 patient:n4 | n3 En D Person | n4 En D Boar"));
        assert!(wants(&wish) && !is_deed(&wish));
        assert_eq!(persons_of(&wish), [Q]);
        assert_eq!((hunted(&wish), loudness(&wish)), (Some(world::beast::BOAR), 1));
        let fact = c(&format!("{FACT} n0 Ev Kill agent:n1 patient:n2 | n1 En D Person | n2 En D Boar"));
        assert!(!wants(&fact) && same_wish(&wish, &wish) && !same_wish(&wish, &fact));

        let debt = c(&format!("{FACT} n0 Ev Owe agent:n1 recipient:n2 theme:n3 | n1 En P3 | n2 En P7 | n3 Nu 5c"));
        assert!(owes(&debt) && !is_lie(&debt) && !is_feeling(&debt));
        assert_eq!((persons_of(&debt), loudness(&debt)), (vec![P, Q], -1));
        let lie = c(&format!("{FACT} n0 Ev Lie agent:n1 recipient:n2 topic:n3 | n1 En P3 | n2 En P7 | n3 Nx 0+0"));
        assert!(is_lie(&lie) && !owes(&lie) && is_deed(&lie));
        assert_eq!((doer(&lie), done_to(&lie), loudness(&lie)), (Some(P), Some(Q), -1));
    }

    /// A kill is belied by the same beast seen ruining the fields on the day or after.
    #[test]
    fn belies_a_claimed_kill_by_a_ruin_of_the_same_beast_on_or_after_that_day() {
        let kill = |beast: &str, day: u32| c(&format!("{FACT} n0 Ev Kill agent:n1 patient:n2 time:n3 | n1 En P3 | n2 En D {beast} | n3 Nu {day}"));
        let ruin = |beast: &str, day: u32| c(&format!("{FACT} n0 Ev Ruin agent:n1 theme:n2 time:n3 | n1 En D {beast} | n2 En D Field | n3 Nu {day}"));
        assert!(belies(&ruin("Boar", 6), &kill("Boar", 5)));
        assert!(belies(&ruin("Boar", 5), &kill("Boar", 5)));
        assert!(!belies(&ruin("Boar", 4), &kill("Boar", 5)), "before the claimed day");
        assert!(!belies(&ruin("Wolf", 6), &kill("Boar", 5)), "another beast");
        assert!(!belies(&kill("Boar", 5), &ruin("Boar", 6)), "the wrong way round");
        assert!(ruined_by_a_beast(&ruin("Boar", 6)) && !ruined_by_a_beast(&kill("Boar", 6)));
        let blurred_day = c(&format!("{FACT} n0 Ev Ruin agent:n1 theme:n2 | n1 En D Boar | n2 En D Field"));
        assert!(!belies(&blurred_day, &kill("Boar", 5)), "no day, no proof");
        // The town's incident of a ruin is a ruin by a boar.
        assert!(ruined_by_a_beast(&claims::incident_seen(3, PL, 4)) && !ruined_by_a_beast(&claims::incident_seen(2, PL, 4)));
        assert!(belies(&claims::incident_seen(3, PL, 6), &claims::boar_kill(P, PL, 5)));
    }

    /// The concepts of the old verbs: a loud one, a quiet one and a plain one, by their text.
    #[test]
    fn loudness_of_each_event_the_game_reads() {
        let of = |text: &str| loudness(&c(&format!("{FACT} {text}")));
        assert_eq!(of("n0 Ev Attack agent:n1 patient:n2 | n1 En P3 | n2 En P7"), 1);
        assert_eq!(of("n0 Ev Flee agent:n1 source:n2 | n1 En P3 | n2 En D Boar"), 1);
        assert_eq!(of("n0 Ev Trespass agent:n1 | n1 En P3"), -1);
        assert_eq!(of("n0 Ev Offer agent:n1 recipient:n2 theme:n3 | n1 En P3 | n2 En P7 | n3 En D Help"), 0);
        assert_eq!(of("n0 Ev Need agent:n1 theme:n2 | n1 En P3 | n2 En D Help"), 0);
    }

    #[test]
    fn the_beast_table_counts_the_beasts_as_the_world_does() {
        assert_eq!(ANIMALS[usize::from(world::social::beast::BOAR)], "Boar");
        assert_eq!(ANIMALS[usize::from(world::social::beast::SQUIRREL)], "Squirrel");
    }
}
