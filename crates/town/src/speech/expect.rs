//! What a resident waits to hear while the talk turns aside (packet P17, docs/lingua.md section 22).
//!
//! The anchor of a talk says what the last reply left to point back at, and the next reply replaces it. A
//! resident that asked "What are you offering?" and was then asked the way to the inn still waits for the
//! goods. One such question is kept beside the anchor. It is a hint for reading a short answer: it holds no
//! price, renews no offer and lets nobody act.

use kernel::{GameTime, PersonId};
use lingua::mentions::{Asker, BackReference};
use lingua::mcl::{legend, Act, Certainty, Ent, Message, Node, Role, Source};

use super::interpret::Anchor;

/// The most open questions kept for a talk.
pub(super) const MAX_OPEN: usize = 3;

/// A question of the resident's own that waits for its answer: the message asked, the role it asks for and when. It
/// belongs to the pair that held the exchange: `owner` asked, `addressee` was asked. Only a line of the addressee to the
/// owner can answer it, so a talk of the same resident with another person, or another resident's question in the
/// same conversation, can never complete it. The pair is by person id; no name, trade or order in a list is used.
#[derive(Clone, Debug)]
pub(super) struct Open {
    pub asked: Message,
    pub role: Role,
    pub at: GameTime,
    /// True when what it asks for is a name (RAPORT A2): a common noun does not fill it, a name does.
    pub names: bool,
    pub owner: PersonId,
    pub addressee: PersonId,
    /// The speech that asked it: the id of its thread on the floor (`Floor::resolve`); 0 for a question no speech is known of.
    pub speech: u64,
}

/// What a fragment of an answer is, for the role it can fill: a person (a name, or one of the people), a time word, a
/// thing, a place.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Class {
    Person,
    Time,
    Thing,
    Place,
}

impl Open {
    /// The open question in a message the resident said: a question for exactly one role. `None` for any other line.
    pub(super) fn of(m: &Message, now: GameTime, owner: PersonId, addressee: PersonId) -> Option<Open> {
        if m.act != Act::AskWh || m.validate().is_err() {
            return None;
        }
        let Some(Node::Ev { roles, .. }) = m.nodes.first() else { return None };
        let mut asked = roles.iter().filter(|(_, id)| matches!(m.nodes.get(usize::from(id.0)), Some(Node::En(Ent::Asked))));
        let (role, _) = *asked.next()?;
        // A shared Asked node in two roles is not one answer slot.
        if asked.next().is_some() {
            return None;
        }
        Some(Open { asked: m.clone(), role, at: now, names: false, owner, addressee, speech: 0 })
    }

    /// Marks the question as one for a name when the plan that asked it is the typed name question (`Name`, the thing asked): the
    /// message cannot tell it from "What do you have?" (`Have agent theme:asked`), the plan can.
    pub(super) fn naming(self, plan: &lingua::speech_plan::SpeechPlan) -> Open {
        let names = plan.utt.content.as_ref().is_some_and(|c| c.pred == lingua::concepts::Concept::Name && c.thing == lingua::say::Arg::Asked);
        Open { names, ..self }
    }

    /// The question as the speech `speech` asked it.
    pub(super) fn said_in(self, speech: u64) -> Open {
        Open { speech, ..self }
    }

    /// Whether the question is still waited for at `now`: it expires `WAITS` after it was asked, also when nobody spoke.
    pub(super) fn live(&self, now: GameTime) -> bool {
        now.since(self.at) <= WAITS
    }

    /// Whether this is a question `owner` put to `addressee`.
    fn between(&self, owner: PersonId, addressee: PersonId) -> bool {
        self.owner == owner && self.addressee == addressee
    }

    /// Whether a fragment of this class can answer the question; `name` is true when the fragment is a name ("Tom"). A question
    /// for a name takes only a name: "Name." is a thing, not one.
    fn fits(&self, class: Class, name: bool) -> bool {
        if self.names {
            return name && self.role == Role::Theme;
        }
        matches!(
            (class, self.role),
            (Class::Person, Role::Agent | Role::Patient | Role::Recipient)
                | (Class::Time, Role::Time)
                | (Class::Thing, Role::Theme)
                | (Class::Place, Role::Place)
        )
    }
}

/// Whether a bare noun answers a question for a name with a thing that is no name ("Name." to "What is your name?"): the
/// fragment is one common noun, and a question of the pair that asks for a name is open. Nothing is taken; the resident says
/// it is not a name and asks again (`Dialogue::NotAName`).
pub(super) fn refused_as_name(opens: &[Open], fragment: &Message, now: GameTime, owner: PersonId, addressee: PersonId) -> bool {
    let [Node::En(filler)] = fragment.nodes.as_slice() else { return false };
    if class_of(filler) != Some(Class::Thing) {
        return false;
    }
    // Only the answer that follows the question: it is the pair's newest, asked a moment ago, and no other question is open.
    let pair: Vec<&Open> = opens.iter().filter(|o| o.live(now) && o.between(owner, addressee)).collect();
    pair.iter().all(|o| o.names) && pair.iter().any(|o| now.since(o.at) <= GameTime::MINUTE)
}

/// The questions for a name that the pair has open are taken off: the name was given another way (a repair completed the line).
pub(super) fn drop_names(opens: &mut Vec<Open>, owner: PersonId, addressee: PersonId) {
    opens.retain(|o| !(o.names && o.between(owner, addressee)));
}

/// Keeps a question, at most `MAX_OPEN` for one pair: the oldest of that pair goes first, the same question asked again by
/// the same pair replaces itself, and every question that has expired is dropped.
pub(super) fn push(opens: &mut Vec<Open>, open: Open) {
    opens.retain(|o| o.live(open.at));
    opens.retain(|o| !o.between(open.owner, open.addressee) || o.role != open.role || o.asked != open.asked);
    if opens.iter().filter(|o| o.between(open.owner, open.addressee)).count() >= MAX_OPEN {
        if let Some(oldest) = opens.iter().position(|o| o.between(open.owner, open.addressee)) {
            opens.remove(oldest);
        }
    }
    opens.push(open);
}

/// The class of the entity a fragment names.
fn class_of(e: &Ent) -> Option<Class> {
    match e {
        Ent::Person(_) | Ent::Name(_) => Some(Class::Person),
        Ent::Place(_) => Some(Class::Place),
        Ent::Thing(_) => Some(Class::Thing),
        Ent::Desc { concept, .. } => Some(match legend::name_of(*concept) {
            "Today" | "Tomorrow" | "Yesterday" | "Tonight" | "Morning" | "Evening" | "Night" | "Day" => Class::Time,
            "Person" | "Man" | "Woman" => Class::Person,
            _ => Class::Thing,
        }),
        _ => None,
    }
}

/// The fragment a bare noun line ("Bread.") is, by its typed construction (`Form::Nominal`): the noun as a one-node message.
/// The reader gives such a line no reading of its own, because it means nothing without the question before it; the
/// resident's own open question is that question. `None` for any other line.
/// A line that is only a name ("Harlley.") is that name.
pub(super) fn nominal_fragment(tongue: &dyn lingua::bridge::Tongue, line: &str) -> Option<Message> {
    if let Some(name) = tongue.named_alone(line) {
        return Message::parse(&format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 En name:0 | names {name}")).ok();
    }
    let Some(lingua::asked::Form::Nominal(item)) = tongue.form_of(line) else { return None };
    Message::parse(&format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 En D {}", legend::name_of(item.mcl()))).ok()
}

/// A fragment that is a noun group, a name or a time word and nothing else ("Tom", "Tomorrow", "A fish") is bound to the
/// newest open question whose role fits its class: the full message, as the one asked says it, with the role filled. The
/// question is taken off. Only a question `owner` put to `addressee` counts, and only until it expires. `None` when the
/// message is not such a fragment, nothing open of the pair fits, two of the pair fit equally (the answer then needs a
/// clarification, never a choice by order), or the result is not valid.
pub(super) fn bind(opens: &mut Vec<Open>, fragment: &Message, now: GameTime, owner: PersonId, addressee: PersonId) -> Option<Message> {
    bind_referred(opens, fragment, now, owner, addressee, None)
}

/// Whether the pair's question that `referred` points back to has expired and is still listed: a late answer to it is told
/// so, not taken. Asked before the expired questions are dropped (`bind_referred`, `push` and `bind_fragment` drop them).
#[allow(dead_code)] // the reader gives no explicit reference to an earlier question yet; the unit tests below pin the rule
pub(super) fn lapsed(opens: &[Open], referred: &Message, now: GameTime, owner: PersonId, addressee: PersonId) -> bool {
    opens.iter().any(|o| o.between(owner, addressee) && !o.live(now) && o.asked.canonical() == referred.canonical())
}

/// `bind` for a line that points back to an earlier question explicitly: `referred` is the message of the question it
/// answers. Among the open questions of the pair that fit, only the one asking exactly that is taken, so two that fit
/// equally no longer tie; a question that was not asked, or has expired, is not taken and nothing is revived. Only the
/// open question is used: it holds no price, so no offer or quote is renewed, and the pair stays the pair's.
pub(super) fn bind_referred(opens: &mut Vec<Open>, fragment: &Message, now: GameTime, owner: PersonId, addressee: PersonId,
    referred: Option<&Message>) -> Option<Message> {
    opens.retain(|o| o.live(now));
    if fragment.validate().is_err() {
        return None;
    }
    let [Node::En(filler)] = fragment.nodes.as_slice() else { return None };
    let class = class_of(filler)?;
    let mut matching = opens.iter().enumerate().filter(|(_, o)| o.between(owner, addressee) && o.fits(class, matches!(filler, Ent::Name(_)))
        && referred.is_none_or(|r| o.asked.canonical() == r.canonical()));
    let (at, open) = matching.next()?;
    // Both possible readings remain live until the speaker distinguishes them.
    if matching.next().is_some() {
        return None;
    }
    let open = open.clone();
    let mut m = open.asked;
    let mut filler = filler.clone();
    if let Ent::Name(k) = filler {
        let name = fragment.names.get(usize::from(k))?.clone();
        let index = match m.names.iter().position(|n| *n == name) {
            Some(i) => i,
            None => {
                m.names.push(name);
                m.names.len() - 1
            }
        };
        filler = Ent::Name(u8::try_from(index).ok()?);
    }
    // The answer is said by the one who was asked: the two change places.
    for node in &mut m.nodes {
        if let Node::En(e) = node {
            match e {
                Ent::Speaker => *e = Ent::Addressee,
                Ent::Addressee => *e = Ent::Speaker,
                _ => {}
            }
        }
    }
    let Some(Node::Ev { roles, .. }) = m.nodes.first() else { return None };
    let id = roles.iter().find(|(r, _)| *r == open.role).map(|(_, id)| *id)?;
    m.nodes[usize::from(id.0)] = Node::En(filler);
    (m.act, m.certainty, m.source) = (Act::Assert, Certainty::Sure, Source::None);
    (m.speaker, m.addressee) = (Ent::Speaker, Ent::Addressee);
    m.validate().ok()?;
    opens.remove(at);
    Some(m)
}

/// What a line that points back to an earlier question explicitly ("About the bread you asked, ...") came to for one pair.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) enum Resumed {
    /// No question of this pair is about that topic, or the reference says the visitor asked it: an ordinary line, and
    /// nothing is taken from the queue.
    Unasked,
    /// The question it points back to was waited for and has expired: the resident says so and takes nothing; it is not revived.
    Expired,
    /// Several live questions of the pair are about that topic and the line does not choose among them: ask which; nothing is taken.
    Ambiguous,
    /// The one question it points back to is still waited for, and the line gives no answer that fits it: it keeps waiting.
    Waiting,
    /// The one question it points back to, answered: the full message, as `bind` says it. The question is off the queue.
    Answered(Message),
}

/// A line that points back to an earlier question (`back`) and may carry an answer (`fragment`, the part after the lead-in read
/// as a bare answer). The question is the pair's own and typed: `back.points_to` looks at the message of each open question of
/// `owner` to `addressee`, never at words. The reference alone may leave two questions; the answer's class then chooses, and
/// two that fit equally stay open. Only the open question is used: it holds no price, so no offer, quote or deed is renewed.
/// "You asked" (or nothing said of who) points at the resident's own questions; "I asked" is the visitor's question and
/// is none of this queue's.
pub(super) fn resume(opens: &mut Vec<Open>, back: &BackReference, fragment: Option<&Message>, now: GameTime, owner: PersonId, addressee: PersonId) -> Resumed {
    if back.asker == Asker::Speaker {
        return Resumed::Unasked;
    }
    let pointed = |o: &Open| o.between(owner, addressee) && back.points_to(&o.asked);
    let live: Vec<Message> = opens.iter().filter(|o| pointed(o) && o.live(now)).map(|o| o.asked.clone()).collect();
    let expired = opens.iter().any(|o| pointed(o) && !o.live(now));
    opens.retain(|o| o.live(now));
    if live.is_empty() {
        return if expired { Resumed::Expired } else { Resumed::Unasked };
    }
    let Some(fragment) = fragment else {
        return if live.len() == 1 { Resumed::Waiting } else { Resumed::Ambiguous };
    };
    let fitting: Vec<&Message> = live.iter().filter(|asked| bind_referred(&mut opens.clone(), fragment, now, owner, addressee, Some(*asked)).is_some()).collect();
    match fitting.as_slice() {
        [only] => bind_referred(opens, fragment, now, owner, addressee, Some(*only)).map_or(Resumed::Waiting, Resumed::Answered),
        [] if live.len() == 1 => Resumed::Waiting,
        _ => Resumed::Ambiguous,
    }
}

/// Replies on something else after which the resident no longer waits.
const ASIDES: u8 = 2;
/// How long it waits (seconds), also when nobody spoke in between.
const WAITS: u64 = 5 * GameTime::MINUTE;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Suspended {
    pub anchor: Anchor,
    /// When the talk turned aside.
    pub at: GameTime,
    pub asides: u8,
}

/// Anchors that leave the resident waiting for the visitor's goods, their number or their price.
fn waits(a: Anchor) -> bool {
    matches!(a, Anchor::Offering | Anchor::Buyer { interested: true, .. })
}

/// Anchors of the same business: what they say about goods stands in place of what was asked before.
pub(super) fn trades(a: Anchor) -> bool {
    matches!(a, Anchor::Offering | Anchor::Buyer { .. } | Anchor::Price { .. } | Anchor::NoStock { .. } | Anchor::NoWares | Anchor::Loan { .. })
}

impl Suspended {
    /// What is waited for once a reply was delivered and the anchor of the talk went from `before` to `after`.
    /// `settled`: the visitor turned the goods down or took its leave.
    pub(super) fn after(last: Option<Self>, before: Anchor, after: Anchor, settled: bool, now: GameTime) -> Option<Self> {
        if settled || trades(after) {
            return None;
        }
        let row = if waits(before) { Some(Self { anchor: before, at: now, asides: 0 }) } else { last };
        row.map(|s| Self { asides: s.asides + 1, ..s }).filter(|s| s.asides <= ASIDES)
    }

    /// The question a short answer about goods goes back to, when nothing nearer is about goods.
    pub(super) fn resumes(last: Option<Self>, nearest: Anchor, now: GameTime) -> Option<Anchor> {
        last.filter(|s| !trades(nearest) && now.since(s.at) <= WAITS).map(|s| s.anchor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The resident (the owner of the questions) and the two people it may ask.
    const ME: PersonId = PersonId(3);
    const VISITOR: PersonId = PersonId(40);
    const OTHER: PersonId = PersonId(41);

    fn message(text: &str) -> Message {
        Message::parse(text).expect("valid MCL fixture")
    }

    fn question_for(concept: &str, owner: PersonId, addressee: PersonId, at: GameTime) -> Open {
        Open::of(&message(&format!(
            "mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev {concept} agent:n1 theme:n2 | n1 En addressee | n2 En asked"
        )), at, owner, addressee).expect("one asked theme")
    }

    fn thing_question(concept: &str) -> Open {
        question_for(concept, ME, VISITOR, GameTime(0))
    }

    fn bread_fragment() -> Message {
        message("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 En D Bread")
    }

    fn verb_of(open: &Open) -> &'static str {
        match open.asked.nodes[0] {
            Node::Ev { concept, .. } => legend::name_of(concept),
            _ => unreachable!(),
        }
    }

    /// A bare noun line is a fragment by its typed construction, so it answers a question even where the reader gave the
    /// line no reading (S2.6: the red `a_bare_answer_completes_only...` had no fragment to bind). Whole lines are none.
    #[test]
    fn a_bare_noun_line_is_a_fragment_that_binds_and_a_whole_line_is_not() {
        let fragment = nominal_fragment(crate::test_tongue::tongue(), "Bread.").expect("a bare noun is a fragment");
        assert!(matches!(fragment.nodes.as_slice(), [Node::En(Ent::Desc { concept, .. })] if legend::name_of(*concept) == "Bread"));
        let mut opens = vec![thing_question("Have")];
        let bound = bind(&mut opens, &fragment, GameTime(1), ME, VISITOR).expect("it answers the one open question");
        assert!(matches!(bound.nodes.first(), Some(Node::Ev { concept, .. }) if legend::name_of(*concept) == "Have"));
        assert!(opens.is_empty());
        for line in ["Do you have bread?", "Hello.", "I want bread."] {
            assert!(nominal_fragment(crate::test_tongue::tongue(), line).is_none(), "{line}");
        }
    }

    #[test]
    fn an_invalid_named_fragment_does_not_consume_the_question() {
        let mut opens = vec![thing_question("Have")];
        let mut invalid = bread_fragment();
        invalid.nodes[0] = Node::En(Ent::Name(0));

        assert!(bind(&mut opens, &invalid, GameTime(1), ME, VISITOR).is_none());
        assert_eq!(opens.len(), 1);
    }

    #[test]
    fn two_questions_that_accept_the_fragment_remain_open_for_clarification() {
        let mut opens = vec![thing_question("Have"), thing_question("Sell")];

        assert!(bind(&mut opens, &bread_fragment(), GameTime(1), ME, VISITOR).is_none());
        assert_eq!(opens.len(), 2);
        assert!(opens.iter().any(|o| verb_of(o) == "Have"));
        assert!(opens.iter().any(|o| verb_of(o) == "Sell"));
    }

    #[test]
    fn a_unique_valid_fragment_fills_and_consumes_one_question() {
        let mut opens = vec![thing_question("Have")];

        let bound = bind(&mut opens, &bread_fragment(), GameTime(1), ME, VISITOR).expect("unique answer");
        assert_eq!(opens.len(), 0);
        assert!(bound.validate().is_ok());
        assert!(matches!(bound.nodes.get(2), Some(Node::En(Ent::Desc { concept, .. })) if legend::name_of(*concept) == "Bread"));
    }

    #[test]
    fn an_open_question_with_multiple_asked_roles_is_rejected() {
        let mut multiple = message("mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Come agent:n1 source:n2 goal:n3 | n1 En addressee | n2 En asked | n3 En #1");
        multiple.nodes[3] = Node::En(Ent::Asked);
        assert!(Open::of(&multiple, GameTime(0), ME, VISITOR).is_none());
    }

    #[test]
    fn a_question_has_its_owner_its_addressee_its_missing_role_and_an_expiry() {
        let open = question_for("Have", ME, VISITOR, GameTime(100));
        assert_eq!((open.owner, open.addressee, open.role, open.at), (ME, VISITOR, Role::Theme, GameTime(100)));
        assert!(open.live(GameTime(100).plus(WAITS)), "still waited for at the last second");
        assert!(!open.live(GameTime(100).plus(WAITS + 1)));
    }

    #[test]
    fn an_answer_from_another_person_or_to_another_resident_completes_nothing() {
        for (owner, addressee) in [(ME, OTHER), (PersonId(4), VISITOR), (VISITOR, ME)] {
            let mut opens = vec![thing_question("Have")];
            assert!(bind(&mut opens, &bread_fragment(), GameTime(1), owner, addressee).is_none(), "{owner:?} {addressee:?}");
            assert_eq!(opens.len(), 1, "the question of the pair stays");
        }
        // The same fragment from the one asked, to the one who asked, does complete it.
        let mut opens = vec![thing_question("Have")];
        assert!(bind(&mut opens, &bread_fragment(), GameTime(1), ME, VISITOR).is_some());
    }

    #[test]
    fn the_same_fragment_binds_only_the_question_of_its_own_pair_when_two_pairs_wait() {
        let mut opens = vec![question_for("Have", ME, OTHER, GameTime(0)), question_for("Sell", ME, VISITOR, GameTime(0))];
        let bound = bind(&mut opens, &bread_fragment(), GameTime(1), ME, VISITOR).expect("one question of the pair");
        assert!(matches!(bound.nodes.first(), Some(Node::Ev { concept, .. }) if legend::name_of(*concept) == "Sell"));
        assert_eq!(opens.len(), 1);
        assert_eq!((opens[0].addressee, verb_of(&opens[0])), (OTHER, "Have"), "the other pair's question is untouched");
    }

    #[test]
    fn an_expired_question_is_not_answered_and_a_new_question_drops_it() {
        let mut opens = vec![thing_question("Have")];
        let late = GameTime(0).plus(WAITS + 1);
        assert!(bind(&mut opens, &bread_fragment(), late, ME, VISITOR).is_none());
        assert!(opens.is_empty(), "expired questions are dropped");
        let mut kept = vec![thing_question("Have")];
        push(&mut kept, question_for("Sell", ME, VISITOR, late));
        assert_eq!(kept.iter().map(verb_of).collect::<Vec<_>>(), vec!["Sell"]);
    }

    #[test]
    fn a_pair_keeps_at_most_max_open_questions_and_never_evicts_another_pairs() {
        let mut opens = vec![question_for("Have", ME, OTHER, GameTime(0))];
        for concept in ["Have", "Sell", "Buy", "Make"] {
            push(&mut opens, question_for(concept, ME, VISITOR, GameTime(0)));
        }
        let of = |opens: &[Open], who: PersonId| opens.iter().filter(|o| o.addressee == who).count();
        assert_eq!((of(&opens, VISITOR), of(&opens, OTHER)), (MAX_OPEN, 1));
        // The oldest of the pair went first; asking one again replaces it rather than adding a copy.
        assert!(!opens.iter().any(|o| o.addressee == VISITOR && verb_of(o) == "Have"));
        push(&mut opens, question_for("Make", ME, VISITOR, GameTime(0)));
        assert_eq!(of(&opens, VISITOR), MAX_OPEN);
    }

    #[test]
    fn an_explicit_reference_takes_the_one_question_it_points_back_to_and_leaves_the_other_open() {
        let (have, sell) = (thing_question("Have"), thing_question("Sell"));
        // Without the reference the two tie (above); pointing back at the first resumes exactly that one.
        let mut opens = vec![have.clone(), sell.clone()];
        assert!(bind(&mut opens, &bread_fragment(), GameTime(1), ME, VISITOR).is_none());
        let bound = bind_referred(&mut opens, &bread_fragment(), GameTime(1), ME, VISITOR, Some(&have.asked)).expect("the referred question");
        assert!(matches!(bound.nodes.first(), Some(Node::Ev { concept, .. }) if legend::name_of(*concept) == "Have"));
        assert_eq!(opens.iter().map(verb_of).collect::<Vec<_>>(), vec!["Sell"], "the other question is untouched");
        // The order of the two does not matter.
        let mut reversed = vec![sell, have.clone()];
        let bound = bind_referred(&mut reversed, &bread_fragment(), GameTime(1), ME, VISITOR, Some(&have.asked)).expect("the referred question");
        assert!(matches!(bound.nodes.first(), Some(Node::Ev { concept, .. }) if legend::name_of(*concept) == "Have"));
        assert_eq!(reversed.len(), 1);
    }

    #[test]
    fn a_reference_to_a_question_never_asked_or_of_another_pair_binds_nothing() {
        let (have, sell) = (thing_question("Have"), thing_question("Sell"));
        let never = thing_question("Make");
        let mut opens = vec![have.clone(), sell];
        assert!(bind_referred(&mut opens, &bread_fragment(), GameTime(1), ME, VISITOR, Some(&never.asked)).is_none());
        assert_eq!(opens.len(), 2, "nothing is consumed on a guess");
        // The same question, asked of another person, cannot be resumed by this one's answer.
        let mut other = vec![question_for("Have", ME, OTHER, GameTime(0))];
        assert!(bind_referred(&mut other, &bread_fragment(), GameTime(1), ME, VISITOR, Some(&have.asked)).is_none());
        assert_eq!(other.len(), 1);
    }

    #[test]
    fn a_reference_to_an_expired_question_is_told_so_and_revives_nothing() {
        let have = thing_question("Have");
        let late = GameTime(0).plus(WAITS + 1);
        let mut opens = vec![have.clone()];
        assert!(lapsed(&opens, &have.asked, late, ME, VISITOR), "asked before the expired question is dropped");
        assert!(!lapsed(&opens, &have.asked, GameTime(1), ME, VISITOR), "a live question has not lapsed");
        assert!(!lapsed(&opens, &have.asked, late, ME, OTHER), "another pair's lapse is not this one's");
        assert!(bind_referred(&mut opens, &bread_fragment(), late, ME, VISITOR, Some(&have.asked)).is_none());
        assert!(opens.is_empty(), "the expired question is dropped, not revived by being pointed at");
        assert!(!lapsed(&opens, &have.asked, late, ME, VISITOR), "once dropped there is nothing left to ask about");
    }
}

#[cfg(test)]
#[path = "expect_names_tests.rs"]
mod name_tests;
