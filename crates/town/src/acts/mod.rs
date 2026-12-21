//! Acts handled by minds (packet 6S2): for each act of the row (order, permit, forbid, advise,
//! complain, praise, comfort, confirm, deny, introduce, report, correct, explain, describe,
//! announce, assign, delegate, cancel, suggest, recommend, doubt, verify, recall, retell) a reply
//! (what a mind says back when it is addressed with the act) and a start (the line a mind says of
//! itself, with the act). Both are built natively: a `Say` for the content, the MCL act set on
//! the message, no adapter. A line is a [`Line`]: the message, and the register it is said in.
//!
//! Nothing here is called by the running town yet: the reader of the typed line still names only
//! the older 16 acts (`english::Act`), so a heard Order, Comfort or Forbid is not told apart before
//! 6L5 gives the reader's message as the only reading. `reply` takes the message of what was heard;
//! `row_of` names the act of a message. The town's hash and pins are untouched. Wiring it into
//! `reply.rs` and `motive.rs` is an option of the owner (see docs/state/6S2.md).
use lingua::english::constructions::{say_in, Who};
use lingua::english::say::{Np, Say};
use lingua::acts::Act as EAct;
use lingua::concepts::Concept;
use lingua::english::{Certainty as ECertainty, Quality, Register, Time};
use lingua::mcl::{Act, Certainty, Ent, Message, Modality, Node, Op};

/// The acts of the row of the master plan, each by its own name. Several are one MCL act
/// (lingua.md section 7.1: Assign and Delegate are Order, Suggest is Propose, Recommend is Advise,
/// Verify is AskIf, Recall and Retell are Report, Explain, Describe and Complain are Assert).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Row {
    Order, Permit, Forbid, Advise, Complain, Praise, Comfort, Confirm, Deny, Introduce, Report,
    Correct, Explain, Describe, Announce, Assign, Delegate, Cancel, Suggest, Recommend, Doubt,
    Verify, Recall, Retell,
}

impl Row {
    /// Every act of the row.
    pub const ALL: [Row; 24] = [
        Row::Order, Row::Permit, Row::Forbid, Row::Advise, Row::Complain, Row::Praise, Row::Comfort,
        Row::Confirm, Row::Deny, Row::Introduce, Row::Report, Row::Correct, Row::Explain,
        Row::Describe, Row::Announce, Row::Assign, Row::Delegate, Row::Cancel, Row::Suggest,
        Row::Recommend, Row::Doubt, Row::Verify, Row::Recall, Row::Retell,
    ];

    /// The act of MCL the line is placed as.
    pub const fn act(self) -> Act {
        match self {
            Row::Order | Row::Assign | Row::Delegate => Act::Order,
            Row::Permit => Act::Permit,
            Row::Forbid => Act::Forbid,
            Row::Advise | Row::Recommend => Act::Advise,
            Row::Complain | Row::Explain | Row::Describe => Act::Assert,
            Row::Praise => Act::Praise,
            Row::Comfort => Act::Comfort,
            Row::Confirm => Act::Confirm,
            Row::Deny => Act::Deny,
            Row::Introduce => Act::Introduce,
            Row::Report | Row::Recall | Row::Retell => Act::Report,
            Row::Correct => Act::Correct,
            Row::Announce => Act::Announce,
            Row::Cancel => Act::Cancel,
            Row::Suggest => Act::Propose,
            Row::Doubt => Act::Doubt,
            Row::Verify => Act::AskIf,
        }
    }

    /// The act a message is, of the row's acts that MCL tells apart: the message's act, and for
    /// an Assert, a complaint (a Bad quality) or an explanation (a `because`). An act that is one
    /// MCL act with another (Assign for Order, Retell for Report) is the first of them.
    pub fn of(m: &Message) -> Option<Row> {
        let root = m.nodes.first();
        Some(match m.act {
            Act::Order => Row::Order,
            Act::Permit => Row::Permit,
            Act::Forbid => Row::Forbid,
            Act::Advise => Row::Advise,
            Act::Praise => Row::Praise,
            Act::Comfort => Row::Comfort,
            Act::Confirm => Row::Confirm,
            Act::Deny => Row::Deny,
            Act::Introduce => Row::Introduce,
            Act::Report => Row::Report,
            Act::Correct => Row::Correct,
            Act::Announce => Row::Announce,
            Act::Cancel => Row::Cancel,
            Act::Propose => Row::Suggest,
            Act::Doubt => Row::Doubt,
            Act::AskIf => Row::Verify,
            Act::Assert => match root {
                Some(Node::Op { op: Op::Because, .. }) => Row::Explain,
                _ if says_bad(m) => Row::Complain,
                _ => Row::Describe,
            },
            _ => return None,
        })
    }
}

fn says_bad(m: &Message) -> bool {
    let bad = lingua::mcl::legend::concept("Bad");
    m.nodes.iter().any(|n| matches!(n, Node::En(Ent::Desc { concept, .. }) if Some(*concept) == bad))
}

/// How a mind stands toward the one who spoke and toward what was said.
#[derive(Clone, Debug)]
pub struct Stance {
    /// 0 to 100: the mind's willingness toward the speaker (the town's `willing_toward`, with bias and suspicion).
    pub willing: u8,
    /// 0 to 100: how far it trusts what the speaker says.
    pub trust: u8,
    /// The speaker has standing to order it (a leader, a keeper in the shop, the household's head).
    pub authority: bool,
    /// The mind can do what a directive asks.
    pub able: bool,
    /// What the mind itself holds of the proposition that was said.
    pub holds: Holds,
    /// The mind's own name, to give back to one who introduced themselves.
    pub name: Option<String>,
}

/// What a mind holds of a proposition.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Holds {
    True,
    False,
    Unknown,
}

impl Stance {
    /// A willing, trusting mind that holds nothing of the matter, can do what is asked and is not in authority.
    pub fn open() -> Stance {
        Stance { willing: 60, trust: 60, authority: false, able: true, holds: Holds::Unknown, name: Some("Yora".to_string()) }
    }
}

/// A line said: its message and the register it is worded in.
#[derive(Clone, PartialEq, Debug)]
pub struct Line {
    pub message: Message,
    pub register: Register,
}

impl Line {
    /// The words of the line, when the composer has words for it.
    pub fn text(&self) -> Option<String> {
        let (speaker, addressee) = (Ent::Speaker, Ent::Addressee);
        let nobody = |_: &Ent| None;
        let who = Who { speaker: &speaker, addressee: &addressee, sex: &nobody, name: &lingua::english::constructions::nobody };
        say_in(&self.message, &who, lingua::english::compose::Style { contract: self.register != Register::Curt }, self.register)
            .ok()
            .filter(|t| !t.trim().is_empty())
    }
}

fn line(act: Act, s: Say, register: Register) -> Line {
    let mut message = s.message();
    message.act = act;
    Line { message, register }
}

/// A line that says no event ("Thank you.", "No.").
fn bare(act: Act, register: Register) -> Line {
    line(act, Say::bare(EAct::Assert), register)
}

/// What was heard, said back from the hearer's side: "I" and "you" change places.
fn turned(heard: &Message, act: Act, register: Register) -> Line {
    let swap = |e: &Ent| match e {
        Ent::Speaker => Ent::Addressee,
        Ent::Addressee => Ent::Speaker,
        other => other.clone(),
    };
    let mut message = heard.clone();
    message.act = act;
    message.certainty = Certainty::Sure;
    message.speaker = Ent::Speaker;
    message.addressee = Ent::Addressee;
    for n in &mut message.nodes {
        if let Node::En(e) = n {
            *e = swap(e);
        }
    }
    Line { message, register }
}

/// What a mind answers when it is addressed with `heard`. None when the message is no act of the row.
/// A mind that does not trust what it is told asks it back ("Did you eat bread yesterday?"): the composer words
/// a Doubt as the plain statement, so the asking is the doubt that reads.
pub fn reply(heard: &Message, st: &Stance, register: Register) -> Option<Line> {
    let row = Row::of(heard)?;
    let polite = if st.willing >= 75 { Register::Warm } else { register };
    let trusting = st.trust >= 40;
    Some(match row {
        // A directive: obeyed when the speaker has standing or the mind is willing, and it can; else refused or called impossible.
        Row::Order | Row::Assign | Row::Delegate => {
            if !(st.authority || st.willing >= 40) {
                bare(Act::Refuse, Register::Curt)
            } else if !st.able {
                let mut l = turned(heard, Act::Deny, register);
                if let Some(Node::Ev { attrs, .. }) = l.message.nodes.first_mut() {
                    attrs.modality = Modality::Can;
                    attrs.negative = true;
                }
                l
            } else {
                bare(Act::Accept, register)
            }
        }
        Row::Permit => bare(Act::Thank, polite),
        Row::Forbid => {
            if st.authority || st.willing >= 40 { bare(Act::Accept, register) } else { bare(Act::Refuse, Register::Curt) }
        }
        Row::Advise | Row::Recommend => {
            if st.willing < 25 {
                bare(Act::Refuse, Register::Curt)
            } else if !trusting {
                turned(heard, Act::AskIf, register)
            } else {
                bare(Act::Thank, polite)
            }
        }
        // A complaint is answered with an apology when the mind is the one complained of (a complaint of a thing or a third person is met with comfort).
        Row::Complain => {
            if st.willing >= 25 { bare(Act::Apologise, polite) } else { bare(Act::Refuse, Register::Curt) }
        }
        Row::Praise | Row::Comfort => bare(Act::Thank, polite),
        Row::Confirm | Row::Announce | Row::Describe | Row::Cancel => bare(Act::Accept, register),
        Row::Deny => match st.holds {
            Holds::True => bare(Act::Insist, register),
            _ => bare(Act::Accept, register),
        },
        Row::Doubt => match st.holds {
            Holds::True => turned(heard, Act::Confirm, register),
            Holds::False => bare(Act::Accept, register),
            Holds::Unknown => bare(Act::Accept, register),
        },
        Row::Introduce => match &st.name {
            Some(n) => line(
                Act::Introduce,
                Say::new(EAct::Assert, Concept::Name).owner(Np::Speaker).thing(Np::Name(n.clone())),
                polite,
            ),
            None => bare(Act::Greet, polite),
        },
        // An explanation (a joined clause) that is not trusted is asked about as a whole: the composer has no question of a "because".
        Row::Explain if !trusting => bare(Act::Clarify, register),
        Row::Report | Row::Recall | Row::Retell | Row::Explain => {
            if trusting { bare(Act::Thank, register) } else { turned(heard, Act::AskIf, register) }
        }
        Row::Correct => match st.holds {
            Holds::False => bare(Act::Insist, register),
            Holds::True => bare(Act::Accept, register),
            Holds::Unknown if trusting => bare(Act::Thank, register),
            Holds::Unknown => turned(heard, Act::AskIf, register),
        },
        Row::Suggest => {
            if st.willing >= 50 { bare(Act::Accept, polite) } else { bare(Act::Refuse, Register::Curt) }
        }
        Row::Verify => match st.holds {
            Holds::True => turned(heard, Act::Confirm, register),
            Holds::False => turned(heard, Act::Deny, register),
            Holds::Unknown => {
                let mut l = bare(Act::Assert, register);
                l.message.certainty = Certainty::DontKnow;
                l
            }
        },
    })
}

/// What a line is about, when a mind starts one of the row's acts: a thing, a person, a place.
#[derive(Clone, Debug)]
pub struct Topic {
    pub thing: Concept,
    pub person: String,
    pub place: Concept,
}

impl Topic {
    /// Bread, Anna, the inn.
    pub fn bread() -> Topic {
        Topic { thing: Concept::Bread, person: "Anna".to_string(), place: Concept::Inn }
    }
}

/// The line a mind starts of itself with `row`'s act about `t`.
pub fn start(row: Row, t: &Topic, register: Register) -> Line {
    let a = || Np::Addressee;
    let thing = || Np::Bare(t.thing);
    let the = || Np::The(t.thing);
    let who = || Np::Name(t.person.clone());
    let modal = |s: Say, m: Modality| s.verb_group(None, None, m);
    let ask = |c| Say::new(EAct::Assert, c);
    let act = row.act();
    let s = match row {
        Row::Order => ask(Concept::Give).agent(a()).patient(Np::Speaker).thing(thing()),
        Row::Assign => ask(Concept::Bring).agent(a()).patient(Np::Speaker).thing(thing()),
        Row::Delegate => ask(Concept::Give).agent(a()).patient(who()).thing(the()),
        Row::Permit => modal(ask(Concept::Come).agent(a()), Modality::Can),
        Row::Forbid => modal(ask(Concept::Come).agent(a()).no(), Modality::Must),
        Row::Advise => modal(ask(Concept::Bring).agent(a()).thing(thing()), Modality::Should),
        Row::Recommend => modal(ask(Concept::Buy).agent(a()).thing(thing()), Modality::Should),
        Row::Complain => ask(Concept::Be).agent(the()).quality(Quality::Bad),
        Row::Praise => ask(Concept::Be).agent(the()).quality(Quality::Good),
        Row::Comfort | Row::Cancel => Say::bare(EAct::Assert),
        Row::Confirm => ask(Concept::Have).agent(Np::Speaker).thing(thing()),
        Row::Deny => ask(Concept::Have).agent(Np::Speaker).thing(thing()).no(),
        Row::Introduce => ask(Concept::Name).owner(Np::Speaker).thing(who()),
        Row::Report => ask(Concept::Eat).agent(who()).thing(thing()),
        Row::Correct => ask(Concept::Be).agent(the()).quality(Quality::Good),
        Row::Explain => ask(Concept::Sleep).agent(Np::Speaker).because(ask(Concept::Eat).agent(Np::Speaker).thing(thing())),
        Row::Describe => ask(Concept::Be).agent(the()).quality(Quality::Fine),
        Row::Announce => ask(Concept::Cost).thing(the()).coins(2),
        Row::Suggest => ask(Concept::Go).agent(Np::Speaker).place(Np::The(t.place)),
        Row::Doubt => ask(Concept::Have).agent(who()).thing(thing()).no(),
        Row::Verify => ask(Concept::Have).agent(a()).thing(thing()),
        Row::Recall => ask(Concept::Eat).agent(Np::Speaker).thing(thing()).time(Time::Yesterday),
        Row::Retell => ask(Concept::Eat).agent(who()).thing(thing()).time(Time::Yesterday).certainty(ECertainty::Heard),
    };
    line(act, s, register)
}

#[cfg(test)]
mod tests;
