//! A line read whole that no other step answers still gets an answer, built from its own message (rule 6 of the
//! constructions brief): one mechanism, not a case per line. It reads the act, the event and the roles only, and it
//! knows nothing the town does not: a yes or a no from the trade or the body, a refusal with the one whose work it
//! is, or a statement taken in and joined to the work on offer.
//!
//! - A request to make or build a thing: what the asker is sent to is the trade the graph names for it. No town can
//!   craft to order, so none accepts: the stall says what it holds, else "I can't make a knife." and who does.
//! - A statement about the speaker's own doing ("I can cut wood."): taken in, and, for a doing that is work, followed
//!   by the work there is.
//! - A wish of the listener asked ("Do you want the meat?"): no, except food when hungry.
//! - "Repeat that" read as a telling of the thing said: the last line again, or that nothing was said.
//! - Paying: the town takes coins, so a ware offered in payment or a question of how to pay is answered so; nothing
//!   is given for nothing.
//! - Two wares wished for in one line: whether each is held.
//! - What can be done at a public place.
//! - A question about a word or a thing nobody here knows: "I don't know.", or "No." to having or being it.
//! - A mood: an insult is denied, a wish of luck is a parting, a mishap excused is thanked for.
//!
//! What is asked with a role nobody fills is the ladder's ("I don't know where the boar is.", `fallback`).
use kernel::{GameTime, PersonId};
use lingua::acts::Act;
use lingua::marks::Register;
use lingua::response::Response;
use lingua::mcl::{legend, Act as MAct, Ent, Message, Modality, Node, NodeId, Role, Tense};
use world::PlaceKind;
use lingua::say::{Np, Say};
use lingua::speech_plan::SpeechPlan;
use lingua::concepts::Concept;
use worldgraph::{graph, Named, NodeId as GraphNode};

use super::habit;
use super::me::Me;
use super::Said;
use crate::reply::Trade;
use crate::speech::Ground;

pub(crate) struct Ask<'a> {
    pub me: PersonId,
    pub asker: PersonId,
    pub now: GameTime,
    pub reg: Register,
    pub g: &'a Ground<'a>,
    pub tr: &'a Trade<'a>,
    /// The last line this resident said in this talk.
    pub again: Option<&'a SpeechPlan>,
}

/// The answer and the sentences after it.
pub(crate) struct Answer {
    pub plan: SpeechPlan,
    pub more: Vec<SpeechPlan>,
    /// The words of the answer, where the plan alone would be worded as something else ("Agreed." is for a deal).
    pub words: Option<lingua::response::Response>,
}

fn one(plan: SpeechPlan) -> Option<Answer> {
    Some(Answer { plan, more: Vec::new(), words: None })
}

/// The doings of a speaker that are work, so that one who tells of them hears of the work there is.
const WORK: [&str; 12] = ["Cut", "Build", "Bring", "Make", "Repair", "Sew", "Dig", "Plant", "Labour", "Aid", "Hunt", "Start"];
/// The other doings of a speaker that are only heard.
const HEARD: [&str; 4] = ["Pay", "Read", "Sell", "Wash"];
/// The deeds of making a thing that a resident can be asked for.
const MAKING: [&str; 4] = ["Make", "Build", "Repair", "Sew"];
/// The kinds of thing that are eaten.
const FOOD: [&str; 6] = ["Bread", "Meal", "Food", "Fish", "Meat", "Apple"];

/// The answer to a line nothing else answered; none for a line this mechanism has no honest answer to.
pub(crate) fn answer(a: &Ask, m: &Message) -> Option<Answer> {
    if crate::slight::classify(m, a.asker, a.me).is_some() {
        return None;
    }
    let asked = matches!(m.act, MAct::AskWh | MAct::AskIf);
    if asked && m.nodes.iter().any(|n| matches!(n, Node::Nx { len, .. } if *len > 0)) {
        return one(super::nonanswer::word_unknown());
    }
    // A line taken back and said again ("Two, sorry, three.") is taken in.
    if m.act == MAct::Correct {
        return one(seen(a));
    }
    // a question word with nothing to ask about: a question back
    if m.act == MAct::AskWh && matches!(m.nodes.first(), Some(Node::En(Ent::Asked))) {
        return one(super::nonanswer::not_followed(None, a.reg));
    }
    if matches!(m.nodes.first(), Some(Node::Op { .. })) {
        return joined(a, m);
    }
    // "I do not agree.": with what was said, which the line does not repeat
    if m.act == MAct::Deny && matches!(m.nodes.first(), Some(Node::En(Ent::Unknown))) {
        return one(seen(a));
    }
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    let role = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id): &(Role, NodeId)| m.nodes.get(usize::from(id.0)));
    let name = legend::name_of(*concept);
    let asked_of_me = matches!(role(Role::Agent), Some(Node::En(Ent::Addressee)));
    let by_speaker = matches!(role(Role::Agent), Some(Node::En(Ent::Speaker)));
    match m.act {
        MAct::Request | MAct::Order if asked_of_me && name == "Tell" && matches!(role(Role::Topic), Some(Node::En(Ent::Desc { concept, given: true, .. })) if legend::name_of(*concept) == "Thing") => {
            one(a.again.cloned().unwrap_or_else(|| super::talk::nothing_said(a.reg)))
        }
        // "Watch out, there are wolves!": what is said to be somewhere is taken in.
        MAct::Assert if name == "Exist" => one(seen(a)),
        // "Nobody told me that.": taken in
        MAct::Assert if attrs.negative && name == "Tell" && matches!(role(Role::Recipient), Some(Node::En(Ent::Speaker))) => one(seen(a)),
        // "Watch out, there are wolves nearby.": one who warns is thanked.
        MAct::Warn => one(Say::bare(Act::Thank).register(a.reg).said()),
        MAct::Request if name == "Forget" => one(Say::bare(Act::Accept).register(a.reg).said()),
        MAct::Request if name == "Say" && is_kind(role(Role::Topic), &["Hope"]) => one(Say::bare(Act::Farewell).register(a.reg).said()),
        // "Tell me about wolves.": a kind the files of the world tell of is told by its own answer (`kinds.rs`).
        // "Don't tell anyone."
        MAct::Request if asked_of_me && name == "Tell" && attrs.negative => one(Say::bare(Act::Accept).register(a.reg).said()),
        MAct::Request if asked_of_me && name == "Tell" && a.tr.worldgraph && super::kinds::read_reply(m, a.reg).is_some() => None,
        MAct::Request if asked_of_me && name == "Tell" => one(dont_know(a)),
        MAct::Request if name == "Be" && is_listener(role(Role::Theme)) && is_kind(role(Role::Quality), &["Quiet"]) => {
            // told to hold one's tongue: the short of patience send the speaker off, the others give way; never "Yes."
            let short = a.g.sim.world().people.get(a.me.index()).is_some_and(|p| p.character.patience <= crate::slight::SHORT_PATIENCE);
            let (words, reg) = if short { (Response::GoAway, Register::Curt) } else { (Response::Agreed, a.reg) };
            Some(Answer { plan: words.plan(reg), more: Vec::new(), words: Some(words) })
        }
        MAct::Assert if asked_of_me && attrs.negative && name == "Make" && is_kind(role(Role::Theme), &["Mistake"]) => {
            one(Say::bare(Act::Thank).register(a.reg).said())
        }
        // A thing from a word nobody knows is read as a bare thing that nothing has named before.
        MAct::AskIf if name == "Have" && is_strange(role(Role::Theme)) => one(refused(a)),
        MAct::AskIf if name == "Be" && is_listener(role(Role::Theme)) && is_strange(role(Role::Quality)) => one(refused(a)),
        MAct::AskIf if name == "Hear" && asked_of_me => one(refused(a)),
        MAct::AskIf if name == "Like" && is_strange(role(Role::Theme).or_else(|| role(Role::Patient))) => one(dont_know(a)),
        MAct::AskIf if name == "Sleep" && asked_of_me => one(dont_know(a)),
        // "Do you believe me?" turns on the trust held in the asker; "Do you believe that ...?" asks of a thing not known.
        MAct::AskIf if name == "Believe" && asked_of_me => one(believes(a, matches!(role(Role::Topic), Some(Node::Ev { concept, .. }) if legend::name_of(*concept) == "Tell"))),
        // "Have you ever been in love?": a matter of one's own that is not told.
        MAct::AskIf if name == "Like" && asked_of_me && matches!(attrs.tense, Some((Tense::Past, _))) && is_kind(role(Role::Theme), &["Person"]) => {
            one(Say::new(Act::Refuse, Concept::Say).agent(Np::Speaker).register(Register::Polite).said())
        }
        // "At the mill.": a word more to what was told before is taken in.
        MAct::Assert if name == "Be" && matches!(role(Role::Theme), Some(Node::En(Ent::Unknown))) && role(Role::Place).is_some() && role(Role::Quality).is_none() => one(seen(a)),
        // "I don't believe you.", "I learned to bake.": taken in.
        MAct::Assert if by_speaker && matches!(name, "Believe" | "Learn") => one(seen(a)),
        MAct::AskIf | MAct::AskWh if name == "Learn" && asked_of_me => one(dont_know(a)),
        // "How long have you done that?": nothing is kept of when a work was begun
        MAct::AskWh if name == "Do" && asked_of_me && matches!(role(Role::Amount), Some(Node::En(Ent::Asked))) => one(dont_know(a)),
        MAct::AskWh if name == "Like" && asked_of_me => one(dont_know(a)),
        MAct::AskWh if name == "Own" && matches!(role(Role::Agent), Some(Node::En(Ent::Asked))) => owners(a, m, role(Role::Theme)?),
        MAct::AskWh if name == "Be" && (role(Role::Cause).is_some() || is_strange(role(Role::Theme)) || matches!(role(Role::Theme), Some(Node::En(Ent::Unknown)))) => one(dont_know(a)),
        // "Let me ask again.": leave to ask once more
        MAct::Request if by_speaker && name == "Ask" => Some(Answer { plan: lingua::response::Response::Continue.plan(a.reg), more: Vec::new(), words: Some(lingua::response::Response::Continue) }),
        // "I'll think about it.", "I'll be careful.": what one says they will do with themselves is agreed to
        MAct::Promise if (by_speaker && name == "Decide") || (name == "Be" && matches!(role(Role::Theme), Some(Node::En(Ent::Speaker))) && role(Role::Quality).is_some()) => {
            let words = lingua::response::Response::Agreed;
            Some(Answer { plan: words.plan(a.reg), more: Vec::new(), words: Some(words) })
        }
        // "Don't make a sword.": an order not to is agreed to, whatever one could make
        MAct::Request | MAct::Order if asked_of_me && attrs.negative && MAKING.contains(&name) => {
            let words = lingua::response::Response::Agreed;
            Some(Answer { plan: words.plan(a.reg), more: Vec::new(), words: Some(words) })
        }
        // "I need a horseshoe.": who makes it says whether they have one; anybody else says who does.
        MAct::Assert if by_speaker && !attrs.negative && name == "Need" && needs(a, m).is_some() => needs(a, m),
        MAct::Request | MAct::Order if asked_of_me && !attrs.negative && name == "Make" && matches!(role(Role::Theme), Some(Node::En(Ent::Entry(_)))) => ordered(a, role(Role::Theme)?),
        MAct::Request | MAct::Order if asked_of_me && MAKING.contains(&name) => match thing_of(role(Role::Theme)) {
            Some(thing) => made(a, *concept, thing),
            None => cannot_do(a, *concept),
        },
        MAct::Request if by_speaker && name == "Pay" && role(Role::Amount).is_some_and(|n| !matches!(n, Node::Nu { .. })) => one(coins(a)),
        MAct::Request if matches!(name, "Buy" | "Sell") && matches!(role(Role::Amount), Some(Node::Nu { n: 0, coins: true })) => one(refused(a)),
        MAct::AskIf if asked_of_me && name == "Bring" => one(refused(a)),
        MAct::Offer if by_speaker && name == "Give" && matches!(role(Role::Recipient), Some(Node::En(Ent::Addressee))) => {
            one(Say::bare(Act::Thank).register(a.reg).said())
        }
        MAct::AskWh if by_speaker && name == "Do" => doings(a, m, role(Role::Place)?),
        MAct::AskIf if asked_of_me && name == "Want" && !attrs.negative => {
            let food = thing_of(role(Role::Theme)).is_some_and(|c| FOOD.contains(&legend::name_of(c)));
            let hungry = food && Me::of(a.me, a.asker, a.now, a.g).is_some_and(|m| m.hungry());
            one(Say::bare(if hungry { Act::Accept } else { Act::Refuse }).register(a.reg).said())
        }
        MAct::Offer | MAct::Assert | MAct::Promise | MAct::Refuse if by_speaker && (WORK.contains(&name) || HEARD.contains(&name)) => {
            // "I see.": the line is taken in, whether it is of what one can do, will do or cannot do.
            let seen = seen(a);
            // One who says they cannot, or will not, is not offered work.
            let able = WORK.contains(&name) && !attrs.negative && m.act != MAct::Refuse && matches!(attrs.modality, Modality::None | Modality::Can);
            let work = able.then(|| crate::reply::work_step(a.me, a.asker, a.g, a.tr, a.reg)).flatten()
                // A need of a good is said only to one who offers that good: an offer of another deed is not asked for it.
                .filter(|p| p.utt.content.as_ref().is_some_and(|c| !c.neg && (c.pred != Concept::Need
                    || [Role::Theme, Role::Patient].into_iter().filter_map(|r| thing_of(role(r))).any(|x| matches!(c.thing, lingua::say::Arg::Thing { concept, .. } if concept.mcl() == x)))));
            Some(Answer { plan: seen, more: work.into_iter().collect(), words: None })
        }
        // "Can you forgive me?": by the grudge held, the same measure as "Are you angry with me?".
        MAct::Request | MAct::AskIf if asked_of_me && name == "Forgive" => {
            let resent = a.g.soc.relation_view(a.me, a.asker).map_or(0, |r| i32::from(r.resentment.0) * 100 / 65_535);
            one(if resent >= crate::slight::COLD_RESENTMENT { refused(a) } else { fine(a) })
        }
        // "I won't do it again.": a promise to refrain is accepted; nothing is asked back.
        MAct::Refuse if by_speaker && name == "Do" => one(fine(a)),
        // "Hurry up.", "Stop.", "Don't go there.", "Look at the mill.": nothing is to be fetched, and it is agreed to.
        MAct::Request | MAct::Permit if matches!(name, "Run" | "Stop") => {
            let words = lingua::response::Response::Agreed;
            Some(Answer { plan: words.plan(a.reg), more: Vec::new(), words: Some(words) })
        }
        // "Look at this." points at nothing that is there to see: only a thing named is looked at.
        MAct::Request if asked_of_me && (attrs.negative || name == "Start" && !leaves_open(m)
            || name == "Look" && matches!(role(Role::Theme), Some(Node::En(Ent::Desc { .. })))) => {
            one(Say::bare(Act::Accept).register(a.reg).said())
        }
        // An offer or a proposal nothing above takes up is still understood; one with a part left open is asked about.
        MAct::Offer if !leaves_open(m) => one(seen(a)),
        // "Let's talk about something else.": agreed; the topic is the visitor's to pick.
        MAct::Propose if name == "Talk" => {
            let words = lingua::response::Response::Agreed;
            Some(Answer { plan: words.plan(a.reg), more: Vec::new(), words: Some(words) })
        }
        MAct::Propose if !leaves_open(m) => one(dont_know(a)),
        // "Can I carry a sword here?": read whole, and the town holds no rule of what a visitor may do.
        // "May I ask you about the boar?", "May I come in?": leave is granted or declined by one's bearing
        MAct::AskIf | MAct::Request if by_speaker && matches!(attrs.modality, Modality::May) && matches!(name, "Ask" | "Tell") => leave(a, lingua::response::Response::Continue),
        MAct::AskIf | MAct::Request if by_speaker && matches!(attrs.modality, Modality::May) && matches!(name, "Come" | "Enter" | "Sit") => leave(a, lingua::response::Response::Agreed),
        // "Can I trust you?": one's honesty is one's own to say
        MAct::AskIf if by_speaker && name == "Have" && is_kind(role(Role::Theme), &["Trust"]) => one(trustworthy(a)),
        MAct::AskIf | MAct::Request if by_speaker && matches!(attrs.modality, Modality::Can | Modality::May) => one(dont_know(a)),
        // "I didn't do it." with no deed in talk: a denial of nothing is taken in.
        MAct::Assert | MAct::Deny if by_speaker && attrs.negative && name == "Do" && matches!(role(Role::Theme), None | Some(Node::En(Ent::Unknown))) => one(seen(a)),
        // "You work hard.": a remark of nothing but what the one spoken to does, read whole, is taken in. What names a thing
        // ("You sell bread.") is weighed by the statement rules.
        MAct::Assert if asked_of_me && !leaves_open(m) && matches!(m.nodes.first(), Some(Node::Ev { roles, .. }) if super::extra::core(m, roles) == 1) => one(seen(a)),
        _ => None,
    }
}

/// Whether a part of the message was left unsaid.
fn leaves_open(m: &Message) -> bool {
    m.nodes.iter().any(|n| matches!(n, Node::En(Ent::Unknown)))
}

/// Whether the asker is believed: what is held of their trustworthiness, and "I don't know." where nothing is held or the
/// question is not of their own word.
fn believes(a: &Ask, of_their_word: bool) -> SpeechPlan {
    match a.g.soc.minds.relation(a.me, a.asker).trust {
        t if of_their_word && t > 0 => Say::bare(Act::Accept).register(a.reg).said(),
        t if of_their_word && t < 0 => refused(a),
        _ => dont_know(a),
    }
}

/// "Who runs The Ember Plow?": those who keep the place, meant by its name or its kind; none when no place is meant.
fn owners(a: &Ask, m: &Message, theme: &Node) -> Option<Answer> {
    let (kind, site) = match theme {
        Node::En(Ent::Name(n)) => {
            let at = super::place::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g };
            let super::site::Named::One(id) = super::site::named(&at, m.names.get(usize::from(*n))?) else { return None };
            (Concept::Place, Some(id.0))
        }
        Node::En(Ent::Desc { concept, given: true, .. }) => (lingua::concepts::from_mcl(*concept)?, None),
        _ => return None,
    };
    let ask = super::own::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g };
    let mut plans = super::work::owners(&ask, lingua::asked::Work::Owner(kind), site)?.into_iter();
    Some(Answer { plan: plans.next()?, more: plans.collect(), words: None })
}

/// "I don't know."
fn dont_know(a: &Ask) -> SpeechPlan {
    super::nonanswer::not_known(None, a.reg)
}

/// Whether a role names one of these concepts.
fn is_kind(node: Option<&Node>, names: &[&str]) -> bool {
    thing_of(node).is_some_and(|c| names.contains(&legend::name_of(c)))
}

/// A bare thing or animal nothing has named before: what a word nobody here knows is read as.
fn is_strange(node: Option<&Node>) -> bool {
    matches!(node, Some(Node::En(Ent::Desc { concept, given: false, .. })) if matches!(legend::name_of(*concept), "Thing" | "Animal"))
}

fn is_listener(node: Option<&Node>) -> bool {
    matches!(node, Some(Node::En(Ent::Addressee)))
}

/// Leave asked for: given by one who is not cold toward the asker.
fn leave(a: &Ask, words: lingua::response::Response) -> Option<Answer> {
    if crate::idiolect::bearing_toward(a.me, a.asker, a.g).warmth == crate::idiolect::Warmth::Cold {
        return one(refused(a));
    }
    Some(Answer { plan: words.plan(a.reg), more: Vec::new(), words: Some(words) })
}

/// "Can I trust you?": "Yes." from an honest one who is not cold; else it is left open.
fn trustworthy(a: &Ask) -> SpeechPlan {
    let honest = a.g.sim.world().people.get(a.me.index()).is_some_and(|p| p.character.honesty >= 60);
    if honest && crate::idiolect::bearing_toward(a.me, a.asker, a.g).warmth != crate::idiolect::Warmth::Cold {
        Say::bare(Act::Accept).register(a.reg).said()
    } else {
        dont_know(a)
    }
}

/// "I see."
fn seen(a: &Ask) -> SpeechPlan {
    Say::new(Act::Exclaim, Concept::See).agent(Np::Speaker).thing(Np::Dummy).register(a.reg).plan()
}

/// "That is all right."
fn fine(a: &Ask) -> SpeechPlan {
    Say::new(Act::Exclaim, Concept::Be).agent(Np::Dummy).quality(lingua::marks::Quality::Fine).register(a.reg).plan()
}

/// "No."
fn refused(a: &Ask) -> SpeechPlan {
    Say::bare(Act::Refuse).register(a.reg).said()
}

/// What is taken in payment.
fn coins(a: &Ask) -> SpeechPlan {
    Say::new(Act::Assert, Concept::Want).agent(Np::Speaker).thing(Np::Bare(Concept::Coin)).register(a.reg).said()
}

/// "Can you keep a secret?": a yes-or-no question whether the one addressed will not tell.
fn asks_silence(m: &Message) -> bool {
    let Some(Node::Op { op: lingua::mcl::Op::Not, args }) = m.nodes.first() else { return false };
    let Some(Node::Ev { concept, roles, .. }) = args.first().and_then(|id| m.nodes.get(usize::from(id.0))) else { return false };
    legend::name_of(*concept) == "Tell"
        && roles.iter().any(|(r, id)| *r == Role::Agent && matches!(m.nodes.get(usize::from(id.0)), Some(Node::En(Ent::Addressee))))
}

/// A line of events under an operator: paying asked about or offered, and two wares wished for at once.
fn joined(a: &Ask, m: &Message) -> Option<Answer> {
    if m.nodes.iter().any(|n| matches!(n, Node::Ev { concept, .. } if legend::name_of(*concept) == "Pay")) {
        return match m.act {
            MAct::AskWh => one(coins(a)),
            MAct::Offer => one(refused(a)),
            _ => None,
        };
    }
    if m.act == MAct::AskWh && m.nodes.iter().any(|n| matches!(n, Node::Ev { concept, .. } if matches!(legend::name_of(*concept), "Die" | "Happen"))) {
        return one(dont_know(a));
    }
    if m.act == MAct::AskIf && asks_silence(m) {
        // one who is much in company lets things slip
        let talkative = a.g.sim.world().people.get(a.me.index()).is_some_and(|p| u32::from(p.temperament.sociability.0) * 100 / 65_535 >= 60);
        return one(Say::bare(if talkative { Act::Refuse } else { Act::Accept }).register(a.reg).said());
    }
    if !matches!(m.act, MAct::Assert | MAct::Request) {
        return None;
    }
    let mut lines = Vec::new();
    for node in &m.nodes {
        let Node::Ev { concept, roles, .. } = node else { continue };
        if !matches!(legend::name_of(*concept), "Need" | "Buy") {
            continue;
        }
        let role = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id): &(Role, NodeId)| m.nodes.get(usize::from(id.0)));
        if !matches!(role(Role::Agent), Some(Node::En(Ent::Speaker))) {
            return None;
        }
        let kind = lingua::concepts::from_mcl(thing_of(role(Role::Theme))?)?;
        let line = Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::A(kind)).register(a.reg);
        // A need with its reason, of a thing that is held: it is a purchase, and the price answers it.
        if holds(a, kind) && m.nodes.iter().any(|n| matches!(n, Node::Op { op: lingua::mcl::Op::Because, .. })) {
            return None;
        }
        lines.push(if holds(a, kind) { line.said() } else { line.no().said() });
    }
    let mut lines = lines.into_iter();
    let plan = lines.next()?;
    Some(Answer { plan, more: lines.collect(), words: None })
}

/// What a public place is for, asked by its name or its kind. A place that is not public gets no answer here.
fn doings(a: &Ask, m: &Message, place: &Node) -> Option<Answer> {
    let places = &a.g.sim.world().places;
    let public = |p: &&world::Place| super::place::public(p.kind);
    let found = match place {
        Node::En(Ent::Name(k)) => {
            let name = m.names.get(usize::from(*k))?;
            let bare = |s: &str| s.to_ascii_lowercase().trim_start_matches("the ").to_string();
            places.iter().filter(public).find(|p| bare(&p.name) == bare(name))?
        }
        Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept)) => {
            let kind = match legend::name_of(*concept) {
                "Inn" => PlaceKind::Tavern,
                "Shop" => PlaceKind::Store,
                _ => return None,
            };
            places.iter().find(|p| p.kind == kind)?
        }
        _ => return None,
    };
    let deeds: &[Concept] = match found.kind {
        PlaceKind::Tavern => &[Concept::Sleep, Concept::Eat],
        PlaceKind::Store => &[Concept::Buy],
        _ => return None,
    };
    let mut lines = deeds.iter().map(|&deed| Say::new(Act::Offer, deed).agent(Np::Addressee).place(Np::Name(found.name.clone())).register(a.reg).said());
    let plan = lines.next()?;
    Some(Answer { plan, more: lines.collect(), words: None })
}

/// Whether the one asked has a ware of the kind at hand.
fn holds(a: &Ask, kind: Concept) -> bool {
    crate::reply::kind_for(kind, a.me, a.g, true).is_some_and(|stock| !crate::reply::own_things(a.g, a.me, stock).is_empty())
}

/// A deed asked of one with no thing named that can be told ("Can you sharpen this?").
fn cannot_do(a: &Ask, deed: lingua::mcl::Concept) -> Option<Answer> {
    one(Say::new(Act::Assert, lingua::concepts::from_mcl(deed)?).agent(Np::Speaker).thing(Np::Dummy)
        .verb_group(None, None, lingua::mcl::Modality::Can).no().register(a.reg).said())
}

/// The kind a role names.
fn thing_of(node: Option<&Node>) -> Option<lingua::mcl::Concept> {
    match node? {
        Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept)) => Some(*concept),
        _ => None,
    }
}

/// The answer to one who needs a thing, from what the asked one holds and makes and who of the town makes it.
fn needs(a: &Ask, m: &Message) -> Option<Answer> {
    let theme = crate::reply::theme_named(m)?;
    let gr = graph();
    let node = match theme {
        Ent::Entry(key) => gr.by_key(*key)?,
        Ent::Desc { concept, of: None, .. } | Ent::Kind(concept) => match gr.named("legend", legend::name_of(*concept))? {
            Named::Concept(node) => node,
            _ => return None,
        },
        _ => return None,
    };
    let mine = a.g.sim.world().people.get(a.me.index()).and_then(|p| crate::graph_view::trade_entry(&p.trade));
    let made_here = mine.is_some_and(|k| makers_of(node).into_iter().any(|x| gr.under(k, &gr.node(x).id)));
    let item = crate::graph_view::item_of_entry(gr, node);
    let held = item.is_some() && crate::reply::GOODS.iter().filter(|k| crate::reply::item_of(**k) == item).any(|k| !crate::reply::own_things(a.g, a.me, *k).is_empty());
    // a thing nobody is known to make or hold is not spoken for
    let other = maker(a, node);
    if !held && !made_here && other.is_none() {
        return None;
    }
    let made = made_here && !held;
    let said = Message {
        act: MAct::Assert,
        speaker: Ent::Speaker,
        addressee: Ent::Addressee,
        certainty: lingua::mcl::Certainty::Sure,
        source: lingua::mcl::Source::None,
        nodes: vec![
            Node::Ev { concept: legend::concept(if made { "Make" } else { "Have" })?, roles: vec![(Role::Agent, NodeId(1)), (Role::Theme, NodeId(2))],
                attrs: lingua::mcl::Attrs { tense: Some((Tense::Now, None)), negative: !held && !made, modality: if made { Modality::Can } else { Modality::None }, ..lingua::mcl::Attrs::NONE } },
            Node::En(Ent::Speaker),
            Node::En(theme.clone()),
        ],
        names: Vec::new(),
    }
    .canonical();
    said.validate().ok()?;
    let plan = habit::worded(crate::speech::default_tongue().plan_of(&said, a.reg)?, said)?;
    Some(Answer { plan, more: if held || made { Vec::new() } else { other.into_iter().collect() }, words: None })
}

/// "Can you make me a sword?": a thing the legend has no name for. The trade that makes it has none ready; any other cannot.
fn ordered(a: &Ask, theme: &Node) -> Option<Answer> {
    let Node::En(Ent::Entry(key)) = theme else { return None };
    let gr = graph();
    let node = gr.by_key(*key)?;
    let mine = a.g.sim.world().people.get(a.me.index()).and_then(|p| crate::graph_view::trade_entry(&p.trade));
    let made_here = mine.is_some() && gr.makers(node).into_iter().any(|x| gr.doer_of(&gr.resolve(x)) == mine);
    // what stands in the stock is not denied
    let item = crate::graph_view::item_of_entry(gr, node);
    let held = item.is_some() && crate::reply::GOODS.iter().filter(|k| crate::reply::item_of(**k) == item).any(|k| !crate::reply::own_things(a.g, a.me, *k).is_empty());
    let said = Message {
        act: MAct::Assert,
        speaker: Ent::Speaker,
        addressee: Ent::Addressee,
        certainty: lingua::mcl::Certainty::Sure,
        source: lingua::mcl::Source::None,
        nodes: vec![
            Node::Ev { concept: legend::concept(if held || made_here { "Have" } else { "Make" })?, roles: vec![(Role::Agent, NodeId(1)), (Role::Theme, NodeId(2))],
                attrs: lingua::mcl::Attrs { tense: Some((Tense::Now, None)), negative: !held, modality: if held || made_here { Modality::None } else { Modality::Can }, ..lingua::mcl::Attrs::NONE } },
            Node::En(Ent::Speaker),
            theme.clone(),
        ],
        names: Vec::new(),
    }
    .canonical();
    said.validate().ok()?;
    one(crate::speech::default_tongue().plan_of(&said, a.reg)?)
}

/// "Can you make me a knife?": what the asked one holds, else that they cannot, and whose work it is.
fn made(a: &Ask, deed: lingua::mcl::Concept, thing: lingua::mcl::Concept) -> Option<Answer> {
    let kind = lingua::concepts::from_mcl(thing)?;
    if holds(a, kind) {
        return one(Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::A(kind)).register(a.reg).said());
    }
    let cannot = Say::new(Act::Assert, lingua::concepts::from_mcl(deed)?).agent(Np::Speaker).thing(Np::A(kind))
        .verb_group(None, None, lingua::mcl::Modality::Can).no().register(a.reg).said();
    let more = match graph().named("legend", legend::name_of(thing)) {
        Some(Named::Concept(node)) => maker(a, node),
        _ => None,
    };
    Some(Answer { plan: cannot, more: more.into_iter().collect(), words: None })
}

/// "The smith makes knives.": who of the town, or what trade, makes a thing, when the graph names one other than the asked.
fn maker(a: &Ask, node: GraphNode) -> Option<SpeechPlan> {
    let gr = graph();
    let kind = *makers_of(node).first()?;
    let mine = a.g.sim.world().people.get(a.me.index()).and_then(|p| crate::graph_view::trade_entry(&p.trade));
    if mine.is_some_and(|k| gr.under(k, &gr.node(kind).id)) {
        return None;
    }
    let ask = habit::Ask { me: a.me, asker: a.asker, reg: a.reg, g: a.g, tr: a.tr, tongue: crate::speech::default_tongue() };
    habit::trade_makes(&ask, gr, kind, node)
}

/// The kinds of people who make a thing: who does the activity that results in it, else whom its entry says it is made by.
pub(crate) fn makers_of(node: GraphNode) -> Vec<GraphNode> {
    let gr = graph();
    // a thing "a person makes" names no maker
    let named = |k: &GraphNode| gr.node(*k).id != "person";
    let doers: Vec<GraphNode> = gr.makers(node).into_iter().filter(|&x| gr.act_spec(x).is_some_and(|y| y.0 == "make")).filter_map(|x| gr.doer_of(&gr.resolve(x))).filter(named).collect();
    if !doers.is_empty() {
        return doers;
    }
    let said = gr.node(node).eff.iter().map(|(f, _)| &gr.feats[*f as usize]).filter(|f| f.dim == "made_by");
    said.filter_map(|f| gr.by_name(&f.val)).filter(named).collect()
}

#[cfg(test)]
#[path = "unanswered_tests.rs"]
mod tests;
