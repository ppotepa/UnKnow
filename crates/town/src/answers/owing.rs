//! Obligations and holdings (rows 10 to 13, 15 and 36 of the contract `family-questions.md`; packet P32c).
//!
//! A debt between two others is refused; what another owes the one asked is told to one it trusts. A promise is not a delivery, so a kept promise is one that was
//! delivered and nothing else. Row 14 ("Whose axe is this?") and row 16 ("Can you spare any bread?") stay with
//! the older path and are `None` here. The resident says "I must give you ..." for what it owes: the language has
//! no word for owing on its side.
//! Evidence: the slice of `Debt` the caller fills, the beliefs of who owes the one asked, and `holdings::own`.

use kernel::{Hash64, PersonId};
use lingua::response::Response;
use lingua::say::{Np, Say};
use lingua::acts::Act;
use lingua::concepts::Concept as C;
use lingua::marks::{Certainty, Quality};
use lingua::mcl::{legend, Aspect, Attrs, Ent, Message, Modality, Node, NodeId, Op, Role, Source, Tense};
use lingua::mcl::gist::{Stuff, Who as GWho};

use super::families::{cannot_say, np_person, refuse, resting, Ask, Debt, DebtKind, DebtState, Event, Reply, Who};
use super::holdings::{self, How};
use super::people::{tells, Tells};
use super::when;
use crate::basis::Basis;

/// The most goods one answer names.
const NAMED: usize = 2;

fn thing_np(d: &Debt) -> Np {
    d.what.and_then(lingua::concepts::from_mcl).map_or(Np::Bare(C::Thing), Np::The)
}

/// What the resident owes the asker, open only: a kept promise is delivered, so it is no longer owed.
fn owed_by_me<'a>(a: &'a Ask) -> impl Iterator<Item = &'a Debt> {
    a.debts.iter().filter(|d| d.by == a.me && d.to == a.asker && d.state != DebtState::Kept)
}

fn owed_to_me<'a>(a: &'a Ask) -> impl Iterator<Item = &'a Debt> {
    a.debts.iter().filter(|d| d.by == a.asker && d.to == a.me && d.state != DebtState::Kept)
}

pub(super) fn answer(a: &Ask, e: &Event) -> Option<Reply> {
    if e.negated {
        return None;
    }
    if e.is("Owe") {
        return owing(a, e);
    }
    // Row 12. Look-alike: "When must Yora give the axe back?" has a third person as agent.
    if e.is("Give") && e.attrs.modality == Modality::Must && e.who(a, Role::Agent) == Who::Asker && e.who(a, Role::Time) == Who::Asked {
        return when_back(a, e);
    }
    // Row 15. Look-alike: "What do you have?" is a state, not the progressive; it stays with the older path.
    if e.is("Have") && e.who(a, Role::Agent) == Who::Me && e.who(a, Role::Theme) == Who::Asked
        && e.attrs.aspect == Some(Aspect::Ongoing)
    {
        return carrying(a);
    }
    None
}

/// Row 13 under a `Not`: "Did I keep my promise?" is `Not(BreakPromise)` by the speaker.
pub(super) fn answer_negated(a: &Ask, e: &Event) -> Option<Reply> {
    // Look-alike: "Did Yora keep the promise?" has a third person as agent and is not told.
    if !(e.is("BreakPromise") && e.past()) {
        return None;
    }
    match e.who(a, Role::Agent) {
        Who::Asker => kept(a),
        Who::Person(_) | Who::Me => cannot_say(a),
        _ => None,
    }
}

/// The largest sum of coins somebody (`by`, or anyone but the asker) is believed to owe the one asked.
fn owed_held<'a>(a: &Ask<'a>, by: Option<PersonId>) -> Option<(PersonId, u16, &'a know::Held)> {
    crate::answers::hush::held_of(&a.g.soc.minds, a.me)
        .filter(|h| h.claim.asserts() && !h.claim.beyond())
        .filter_map(|h| {
            let gist = h.claim.gist();
            match (gist.agent, gist.thing) {
                (GWho::Person(p), Stuff::Coins(n)) if gist.verb == "Owe" && gist.patient == GWho::Person(a.me)
                    && p != a.asker && by.is_none_or(|b| b == p) => Some((p, n, h)),
                _ => None,
            }
        })
        .max_by_key(|(p, n, _)| (*n, std::cmp::Reverse(p.0)))
}

/// "Malin Marler owes me 8 coins.", as sure as the belief is.
fn owes_me(a: &Ask, who: PersonId, coins: u16, h: &know::Held) -> Option<Reply> {
    let name = a.g.sim.world().people.get(who.index())?.name.clone();
    let attrs = Attrs { tense: Some((Tense::Now, None)), aspect: Some(Aspect::State), negative: false, modality: Modality::None };
    let roles = vec![(Role::Agent, NodeId(1)), (Role::Recipient, NodeId(2)), (Role::Amount, NodeId(3))];
    let m = Message {
        act: lingua::mcl::Act::Assert,
        speaker: Ent::Speaker,
        addressee: Ent::Addressee,
        certainty: super::query::certainty_of(h),
        source: Source::None,
        nodes: vec![Node::Ev { concept: legend::concept("Owe")?, roles, attrs }, Node::En(Ent::Name(0)), Node::En(Ent::Speaker), Node::Nu { n: u32::from(coins), coins: true }],
        names: vec![name],
    };
    m.validate().ok()?;
    let plan = a.tongue.plan_of(&m, a.reg)?;
    let mut key = Hash64::new();
    h.claim.hash_into(&mut key);
    Some(Reply { plan, source: None, words: None, basis: Basis::Held(key.finish()), why: None })
}

/// "anyone": a person nobody is meant by.
fn anyone(n: Option<&Node>) -> bool {
    match n {
        Some(Node::En(Ent::Unknown)) => true,
        Some(Node::En(Ent::Desc { concept, of: None, given: false, .. })) => legend::name_of(*concept) == "Person",
        _ => false,
    }
}

/// Rows 10 and 11. A debt between two others is not told, whoever asks.
fn owing(a: &Ask, e: &Event) -> Option<Reply> {
    let (agent, to) = (e.who(a, Role::Agent), e.who(a, Role::Recipient));
    let theme = e.who(a, Role::Theme);
    match (agent, to) {
        // Row 10: "Do you owe me anything?"
        (Who::Me, Who::Asker) => {
            let owed: Vec<&Debt> = owed_by_me(a).take(NAMED).collect();
            if owed.is_empty() {
                return Reply::fixed(a, Response::NothingOwed { mine: true });
            }
            Reply::of(must_give(a, &owed, Np::Speaker, Np::Addressee))
        }
        // Row 11: "What do I owe you?"
        (Who::Asker, Who::Me) if theme == Who::Asked => {
            let owed: Vec<&Debt> = owed_to_me(a).take(NAMED).collect();
            if owed.is_empty() {
                return Reply::fixed(a, Response::NothingOwed { mine: false });
            }
            Reply::of(must_give(a, &owed, Np::Addressee, Np::Speaker))
        }
        // "Who owes you money?", "Does Malin owe you money?": what is believed, told to one the resident trusts.
        (doer @ (Who::Asked | Who::Person(_)), Who::Me) => {
            let by = match doer {
                Who::Person(p) => Some(p),
                _ => None,
            };
            let Some((who, coins, h)) = owed_held(a, by) else {
                return if by.is_some() { resting(cannot_say(a), Basis::Inferred("nothing-held")) } else { None };
            };
            if tells(a.g.soc.minds.relation(a.me, a.asker).trust) != Tells::Openly {
                return refuse(a);
            }
            owes_me(a, who, coins, h)
        }
        // "Does anyone owe you money?"
        (_, Who::Me) if e.m.act == lingua::mcl::Act::AskIf && anyone(e.node(Role::Agent)) => {
            let Some((who, coins, h)) = owed_held(a, None) else {
                return Reply::of(Say::bare(Act::Refuse).register(a.reg));
            };
            if tells(a.g.soc.minds.relation(a.me, a.asker).trust) != Tells::Openly {
                return refuse(a);
            }
            owes_me(a, who, coins, h)
        }
        // Somebody else owes, or is owed: not the asker's business and not told.
        (Who::Person(_), _) | (_, Who::Person(_)) => refuse(a),
        _ => None,
    }
}

/// "I must give you the axe.", for at least one thing owed.
fn must_give(a: &Ask, owed: &[&Debt], giver: Np, to: Np) -> Say {
    let base = |thing: Np| Say::new(Act::Assert, C::Give).agent(giver.clone()).patient(to.clone()).thing(thing)
        .verb_group(None, None, Modality::Must).register(a.reg);
    match owed {
        [] => base(Np::Bare(C::Thing)),
        [one] => base(thing_np(one)),
        [first, second, ..] => base(thing_np(first)).link(Op::And, vec![base(thing_np(second))], None),
    }
}

/// Row 12: the day a loan of that kind is due. A promise has a due day too, but only a loan is "given back".
fn when_back(a: &Ask, e: &Event) -> Option<Reply> {
    let Who::Kind(kind) = e.who(a, Role::Theme) else { return None };
    let Some(loan) = a.debts.iter().find(|d| d.kind == DebtKind::Loan && d.by == a.asker && d.to == a.me && d.what == Some(kind) && d.state != DebtState::Kept) else {
        return cannot_say(a);
    };
    let mut s = Say::new(Act::Assert, C::Give).agent(Np::Addressee).patient(Np::Speaker).thing(thing_np(loan))
        .verb_group(Some(Tense::Future), None, Modality::Must).register(a.reg);
    s = match when::day_word(u64::from(loan.due_day), a.now) {
        Some(t) => s.time(t),
        None => return cannot_say(a),
    };
    Reply::of(s)
}

/// Row 13: a promise of the asker to the resident is kept when it was delivered. Said as the delivery, never as the word.
fn kept(a: &Ask) -> Option<Reply> {
    let mine: Vec<&Debt> = a.debts.iter().filter(|d| d.kind == DebtKind::Promise && d.by == a.asker && d.to == a.me).collect();
    let Some(first) = mine.iter().find(|d| d.state != DebtState::Kept).or_else(|| mine.first()) else { return cannot_say(a) };
    let given = Say::new(Act::Assert, C::Give).agent(Np::Addressee).patient(Np::Speaker).thing(thing_np(first)).register(a.reg);
    if first.state == DebtState::Kept {
        Reply::of(given.verb_group(Some(Tense::Past), None, Modality::None))
    } else {
        Reply::of(given.verb_group(Some(Tense::Past), Some(Aspect::Done), Modality::None).negated(true))
    }
}

/// Row 15: what is in its hands. Never a purse, never the stock of a workplace.
fn carrying(a: &Ask) -> Option<Reply> {
    let mut concepts: Vec<C> = Vec::new();
    for h in holdings::own(a.me, a.g, a.now).into_iter().filter(|h| h.how == How::InHand) {
        let c = crate::concepts::eng_of_thing(h.kind);
        if !concepts.contains(&c) {
            concepts.push(c);
        }
    }
    concepts.truncate(NAMED);
    let have = |c: C| Say::new(Act::Assert, C::Have).agent(Np::Speaker).thing(Np::A(c)).register(a.reg);
    match concepts.as_slice() {
        [] => Reply::fixed(a, Response::NothingHeld),
        [one] => Reply::of(have(*one)),
        [first, second, ..] => Reply::of(have(*first).link(Op::And, vec![have(*second)], None)),
    }
}

/// Row 36, "How well do you know Yora?": the familiarity the resident holds of that person, in three words.
pub(super) fn acquaintance(a: &Ask, whom: kernel::PersonId) -> Option<Reply> {
    if whom == a.me {
        return None;
    }
    let f = a.g.soc.minds.relation(a.me, whom).familiarity;
    let know = Say::new(Act::Assert, C::Know).agent(Np::Speaker).thing(np_person(a, whom)?).register(a.reg);
    Reply::of(if f == 0 {
        know.negated(true)
    } else if f < crate::culture::KNOWN {
        know.certainty(Certainty::Think)
    } else if f < super::people::WELL_AT {
        know
    } else {
        know.quality(Quality::Well)
    })
}

/// Whether the event is of this family's rows (10 to 13, 15), by concept and roles only.
pub(super) fn mine(e: &Event) -> bool {
    if e.negated {
        return e.is("BreakPromise");
    }
    e.is("Owe")
        || (e.is("Give") && e.attrs.modality == Modality::Must && e.asks(Role::Time))
        || (e.is("Have") && e.is_me(Role::Agent) && e.asks(Role::Theme))
}
