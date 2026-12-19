//! Ways and suppositions (rows 43 to 45 of the contract `family-questions.md`; packet P32c).
//!
//! `methods::how` is the resident's own knowledge, so for the asker only what the resident would tell anyone is
//! said from it: who sells the good, where, whom to ask. What the resident itself could do is told only to
//! the question about the resident. A supposition ("What if I sold you flour?") says that it is one, runs
//! `methods::after` on what the resident believes of itself, and offers nothing.

use lingua::english::say::{Np, Say};
use lingua::english::{Act, Certainty, Concept as C};
use lingua::mcl::{IfKind, Message, Modality, Node, Op, Role};

use super::exchange::{self, Standing};
use super::families::{cannot_say, np_person, np_place, Ask, Event, Reply, Who};
use crate::methods::{self, Assumed, Coins, Goal, Qty, Route, Source, State, Step, What, Why};

/// The most ways one answer names.
const NAMED: usize = 2;

/// Rows 43 and 44 reach the town as a form of the talk (`families::ways`), not as a message.
pub(super) fn answer(_a: &Ask, _e: &Event) -> Option<Reply> {
    None
}

fn source_np(a: &Ask, s: Source) -> Option<Np> {
    match s {
        Source::Person(p) => np_person(a, p),
        Source::Place(p) => np_place(a, p),
    }
}

/// "How can I get bread?" (`mine`) and "How could you get flour?" (not `mine`).
pub(super) fn ways(a: &Ask, mine: bool, goods: C) -> Option<Reply> {
    crate::reply::kind_of(goods)?;
    let search = methods::how(&Goal::Have { concept: goods, qty: 1 }, a.me, a.g, a.now, a.tr);
    if mine {
        for_asker(a, goods, &search)
    } else {
        for_me(a, goods, &search)
    }
}

/// For the asker: who sells it or has it, where, and whom to ask. The resident's own purse, recipes and stock are not told.
fn for_asker(a: &Ask, goods: C, search: &methods::Search) -> Option<Reply> {
    let mut says: Vec<Say> = Vec::new();
    // A way through a stock the resident believes is gone helps nobody. What its own purse allows is not told.
    let gone = |m: &&methods::Method| m.steps.iter().any(|s| s.state == State::Blocked(Why::NoStock));
    for step in search.methods.iter().filter(|m| !gone(m)).flat_map(|m| m.steps.iter()) {
        let say = match step.what {
            // Who sells it, or where it is sold. Somebody who only has it ("Stock") is not said to sell it.
            What::Buy { from, .. } => {
                if from == Source::Person(a.asker) {
                    continue;
                }
                source_np(a, from).map(|np| Say::new(Act::Assert, C::Sell).agent(np).thing(Np::Bare(goods)))
            }
            // Whom to ask.
            What::Ask { whom, .. } if whom != a.asker => np_person(a, whom)
                .map(|np| Say::new(Act::Assert, C::Ask).agent(Np::Addressee).patient(np).verb_group(None, None, Modality::Can)),
            _ => None,
        };
        if let Some(s) = say.map(|s| s.register(a.reg)) {
            if says.iter().all(|k| k.message() != s.message()) {
                says.push(s);
            }
        }
        if says.len() == NAMED {
            break;
        }
    }
    let mut it = says.into_iter();
    match (it.next(), it.next()) {
        (Some(first), Some(second)) => Reply::of(first.link(Op::And, vec![second], None)),
        (Some(first), None) => Reply::of(first),
        _ => cannot_say(a),
    }
}

/// For the resident: its best method, and what it lacks when the method falls short.
fn for_me(a: &Ask, goods: C, search: &methods::Search) -> Option<Reply> {
    let Some(best) = search.methods.first() else {
        return Reply::of(Say::new(Act::Assert, C::Find).agent(Np::Speaker).thing(Np::Bare(goods)).negated(true)
            .verb_group(None, None, Modality::Can).certainty(Certainty::Think).register(a.reg));
    };
    let can = |s: Say| s.verb_group(None, None, Modality::Can).register(a.reg);
    let main = match best.route {
        Route::Held => Say::new(Act::Assert, C::Have).agent(Np::Speaker).thing(Np::A(goods)).register(a.reg),
        Route::Bought => can(Say::new(Act::Assert, C::Buy).agent(Np::Speaker).thing(Np::A(goods))),
        Route::Given => match best.steps.iter().find_map(|s| match s.what {
            What::Ask { whom, .. } | What::Receive { from: whom, .. } => np_person(a, whom),
            _ => None,
        }) {
            Some(np) => can(Say::new(Act::Assert, C::Ask).agent(Np::Speaker).patient(np)),
            None => can(Say::new(Act::Assert, C::Take).agent(Np::Speaker).thing(Np::A(goods))),
        },
        Route::Made => can(Say::new(Act::Assert, C::Make).agent(Np::Speaker).thing(Np::A(goods))),
    };
    // What it lacks, from the method's own reason.
    let lacks = match best.reason() {
        Some(State::Blocked(Why::NoCoins)) => Some(Say::new(Act::Assert, C::Have).agent(Np::Speaker).thing(Np::Bare(C::Coin)).negated(true).register(a.reg)),
        Some(State::Blocked(Why::NoStock)) => Some(Say::new(Act::Assert, C::Have).agent(Np::Speaker).thing(Np::Bare(goods)).negated(true).register(a.reg)),
        _ => None,
    };
    Reply::of(match lacks {
        Some(l) => main.link(Op::And, vec![l], None),
        None => main,
    })
}

/// Row 45: "What if I sold you flour?" The root is an `If`; its condition is the sale. Said as a supposition, no offer.
pub(super) fn supposition(a: &Ask, m: &Message) -> Option<Reply> {
    let Some(Node::Op { op: Op::If(_), args }) = m.nodes.first() else { return None };
    let cond = Event::at(m, usize::from(args.first()?.0))?;
    // Look-alike: "What if Yora sold you flour?" has a third person as the seller.
    if !(cond.is("Sell") && cond.who(a, Role::Agent) == Who::Asker && cond.who(a, Role::Recipient) == Who::Me) {
        return None;
    }
    let Who::Kind(c) = cond.who(a, Role::Theme) else { return None };
    let goods = lingua::concepts::from_mcl(c)?;
    let kind = crate::reply::kind_of(goods)?;
    let from = Assumed::believed(a.me, a.g);
    let state = if from.coins == Coins::Empty { State::Blocked(Why::NoCoins) } else { State::Holds };
    let step = Step { what: What::Buy { from: Source::Person(a.asker), kind, qty: 1 }, state, standing: Standing::Believed };
    let to = methods::after(&step, &from);
    let gets = to.goods.iter().any(|&(k, q)| k == kind && matches!(q, Qty::Known(n) if n > 0));
    let needed = exchange::needs(a.me, a.g, a.now).iter().any(|n| n.concept == goods);
    let supposed = Say::new(Act::Assert, C::Sell).agent(Np::Addressee).patient(Np::Speaker).thing(Np::Bare(goods));
    let result = if state != State::Holds {
        Say::new(Act::Assert, C::Pay).agent(Np::Speaker).negated(true).verb_group(None, None, Modality::Can)
    } else if gets && needed {
        Say::new(Act::Assert, C::Take).agent(Np::Speaker).thing(Np::Bare(goods)).verb_group(None, None, Modality::Should)
    } else if gets {
        Say::new(Act::Assert, C::Have).agent(Np::Speaker).thing(Np::Bare(goods))
    } else {
        return cannot_say(a);
    };
    Reply::of(result.certainty(Certainty::Guess).register(a.reg).link(Op::If(IfKind::Open), vec![supposed], None))
}

/// The events of the family: none. Its rows are the forms `Way` and the `If` root (`supposition`), which
/// `families::answer_with` asks by the shape of the message.
pub(super) fn mine(_e: &Event) -> bool {
    false
}
