//! Plans and waits for the lines no one asked for, and small readings of the world.

use super::*;
use crate::listening::Stakes;

/// What a line of the resident is about: the thing of its first reading.
pub fn topic_of(text: &str) -> Option<Concept> {
    let a = crate::speech::default_tongue().analyze(text, &LanguageContext::everything());
    match &a.readings.first()?.utt.content.as_ref()?.thing {
        Arg::Thing { concept, .. } => Some(*concept),
        _ => None,
    }
}

/// How long `me` waits for `to` to answer: seconds to the prompt, and from it to the closing. Patience
/// from `reply::patience_toward`; a hungry resident waits less.
pub fn waits(me: PersonId, to: PersonId, g: &Ground) -> (u64, u64) {
    let patience = reply::patience_toward(me, to, g).clamp(0, 100) as u64;
    let (mut prompt, mut close) = if is_visitor(to, g) {
        (PROMPT_MIN + patience * 2, CLOSE_MIN + patience * 3)
    } else {
        (PROMPT_BETWEEN + patience / 5, CLOSE_BETWEEN + patience / 2)
    };
    if reply::Mood::of(me, g).hungry {
        prompt = prompt * 3 / 4;
        close = close * 3 / 4;
    }
    (prompt, close)
}

/// Whether `who` is a visitor (the player) and not a resident: it has no body in the simulation. The one rule
/// by which the talk toward a visitor differs from the talk between residents.
pub fn is_visitor(who: PersonId, g: &Ground) -> bool {
    who.index() >= g.sim.bodies().len()
}

/// Whether `me` is serving: at its own workplace, a place that sells (its room holds a counter or a shelf), where
/// the visitor is its work. The kind of the place is read from its room's fittings, never a trade's name.
pub fn serving(me: PersonId, g: &Ground) -> bool {
    let Some(work) = g.sim.world().people.get(me.index()).map(|p| p.work) else { return false };
    g.stands.iter().find(|s| s.who == me).and_then(|s| s.place) == Some(work) && crate::answers::exchange::sells_at(g, work)
}

/// Whether work or a promise keeps `me` from a visitor: at work at something other than serving, or pledged.
pub fn busy_toward_visitor(me: PersonId, to: PersonId, g: &Ground) -> bool {
    let at_work = g.sim.bodies().get(me.index()).is_some_and(|b| b.activity == Activity::Work);
    (at_work && !(is_visitor(to, g) && serving(me, g))) || reply::pledged(me, g)
}

/// Why `me` ends the talk with `to` now, after `n` replies in a row, if it does.
pub fn leaving(me: PersonId, to: PersonId, g: &Ground, n: u32) -> Option<Leaving> {
    leaving_with_listening(me, to, g, n, None, Stakes::default())
}

/// As [`leaving`], modulated by `me`'s dynamic `listening` level (`0..=100`) when active (`Organic.listening`), and held
/// back by the `stakes` of the talk. Nobody takes leave to go where they already stand, and only a grudge ends a talk
/// with something open in it: terms, a matter unfinished, a price named, or a wrong told today.
pub fn leaving_with_listening(me: PersonId, to: PersonId, g: &Ground, n: u32, listening: Option<u8>, stakes: Stakes) -> Option<Leaving> {
    let patience = reply::patience_toward(me, to, g).clamp(0, 100) as u32;
    let hungry = g.living.is_some_and(|l| l.hunger(me) >= HUNGRY);
    let hour = g.sim.now().hour();
    let busy = busy_toward_visitor(me, to, g);
    let visitor = is_visitor(to, g);
    let why = if n >= 2 && reply::willing_toward(me, to, g) < GRUDGE {
        Some(Leaving::Grudge)
    } else if n >= 2 && hungry {
        Some(Leaving::Hunger)
    } else if n >= 3 && (LATE_FROM..24).contains(&hour) && !serving(me, g) {
        Some(Leaving::Late)
    } else if let Some(lvl) = listening {
        let (low, bored_at, work_at) = if visitor { (20, 6, 8 + patience / 8 + u32::from(lvl) / 10) } else { (30, 3, 3 + patience / 34 + u32::from(lvl) / 15) };
        if lvl < low && n >= bored_at {
            Some(if busy { Leaving::Busy } else { Leaving::Bored })
        } else if busy && n >= work_at {
            Some(Leaving::Work)
        } else {
            None
        }
    } else if busy && n >= if visitor { 8 + patience / 8 } else { 3 + patience / 34 } {
        Some(Leaving::Work)
    } else {
        None
    };
    let why = why?;
    let here = g.stands.iter().find(|s| s.who == me).and_then(|s| s.place);
    if destination(g.sim.world(), me, why).is_some_and(|p| here == Some(p)) {
        return None;
    }
    let held = why != Leaving::Grudge
        && (stakes.unfinished
            || g.quote.is_some_and(|q| q.me == me && q.asker == to)
            || terms_open(me, to, g)
            || wronged_today(me, to, g));
    (!held).then_some(why)
}

/// Whether `me` holds a wrong that `to` told it today.
fn wronged_today(me: PersonId, to: PersonId, g: &Ground) -> bool {
    let today = g.sim.now().day();
    g.soc.minds.held_of(me).iter().any(|h| h.teller == Some(to) && h.acquired.day() == today && h.claim.wrong())
}

/// "I am going to the inn.": where one who says it must go is going, when it goes anywhere.
pub fn whither(world: &world::World, who: PersonId, why: Leaving) -> Option<String> {
    let place = world.places.get(destination(world, who, why)?.index())?;
    let plan = Say::new(Act::Assert, Concept::Go).agent(Np::Speaker).place(Np::site(place.name.clone(), place.id.0)).ongoing().plan();
    Some(crate::speech::default_tongue().realize(&plan, &LanguageContext::everything()).text)
}

/// True when the two have terms of an open request between them that are agreed or countered, in either direction.
pub(super) fn terms_open(me: PersonId, to: PersonId, g: &Ground) -> bool {
    use crate::report::Answer;
    g.requests.iter().any(|r| {
        r.open() && r.terms.iter().any(|t| matches!(t.answer, Answer::Agree | Answer::Counter) && ((t.taker == to && t.with == me) || (t.taker == me && t.with == to)))
    })
}

/// Where a resident who says it must go is to go: to its work for "I should get back to work.", to a
/// place with food for "I must get something to eat." (the inn if there is one, else home), home when late.
/// `None` for a grudge or boredom (the body stays where it is).
pub fn destination(world: &world::World, who: PersonId, why: Leaving) -> Option<kernel::PlaceId> {
    let p = world.people.get(who.index())?;
    match why {
        Leaving::Work | Leaving::Busy => Some(p.work),
        Leaving::Hunger => world.places.iter().find(|pl| pl.kind == world::PlaceKind::Tavern).map(|pl| pl.id).or(Some(p.home)),
        Leaving::Late => Some(p.home),
        Leaving::Grudge | Leaving::Bored => None,
    }
}

/// How long the errand of a resident who walks on lasts.
pub const ERRAND_FOR: u64 = 20 * GameTime::MINUTE;

/// The current stock held by the resident for a concept that names a kind of thing.
pub fn stock_count(me: PersonId, concept: Concept, g: &Ground) -> Option<u32> {
    g.living?;
    let kind = reply::kind_for(concept, me, g, true)?;
    Some(reply::own_things(g, me, kind).iter().map(|&(_, qty)| u32::from(qty)).sum())
}

/// What more `me` holds on the topic of the answer it just gave, if anything: the stock of the thing
/// whose price it named, as it holds it (`reply::own_things`, the stock the price was asked of), said as the composer words it.
pub fn more(me: PersonId, said: &lingua::speech_plan::Utterance, g: &Ground) -> Option<(Concept, u32, String)> {
    let c = said.content.as_ref()?;
    if said.act != Act::Assert || c.pred != Concept::Cost {
        return None;
    }
    let Arg::Thing { concept, .. } = c.thing else { return None };
    let n = stock_count(me, concept, g)?;
    if n == 0 {
        return None;
    }
    let plan = Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(concept)).qty(n).plan();
    let words = crate::speech::default_tongue().realize(&plan, &LanguageContext::everything()).text;
    Some((concept, n, crate::speech::default_tongue().afterthought(&words)))
}

/// A plan for the lines that are no answer to anything: the text says it, the plan only names the act.
pub fn plan_of(kind: Kind) -> lingua::speech_plan::SpeechPlan {
    Say::bare(match kind {
        Kind::Prompt | Kind::Return => Act::AskIf,
        Kind::Close => Act::Exclaim,
        Kind::After => Act::Assert,
        Kind::Leave(_) | Kind::Farewell(_) => Act::Farewell,
        Kind::Woken | Kind::Decline => Act::Refuse,
        Kind::Parting { thanks: true } => Act::Accept,
        Kind::Parting { thanks: false } => Act::Farewell,
        Kind::Remind(_) => Act::Assert,
        Kind::Check(_) | Kind::Which => Act::AskIf,
        Kind::Undone(_) => Act::Refuse,
    })
    .plan()
}

/// The deed a message names, as `Say` words it of the one spoken to: "bring the bread", "pay me 5 coins".
pub(crate) fn deed_say(m: &Message, me: PersonId, act: Act) -> Option<Say> {
    let Some(Node::Ev { concept, roles, .. }) = m.nodes.first() else { return None };
    let mut say = Say::new(act, lingua::concepts::from_mcl(*concept)?).agent(Np::Addressee);
    for (role, id) in roles {
        match (role, m.nodes.get(usize::from(id.0))?) {
            (Role::Recipient | Role::Patient | Role::Theme, Node::En(Ent::Person(p))) if *p == me.0 => say = say.patient(Np::Speaker),
            (Role::Patient | Role::Theme, Node::En(Ent::Desc { concept, .. })) => {
                if let Some(c) = lingua::concepts::from_mcl(*concept) {
                    say = say.thing(Np::The(c));
                }
            }
            (Role::Amount, Node::Nu { n, coins: true }) => say = say.coins(*n),
            _ => {}
        }
    }
    Some(say)
}

/// "You said that you would kill the boar.": a report of the other's own words (`Op::Says`, the act `Report`: the saying in the past, the future of the deed backshifted to "would"); what the resident reminds the other of, from the duty's content.
pub fn remind_text(d: &crate::norms::Duty, me: PersonId) -> Option<String> {
    let say = deed_say(&d.content, me, Act::Assert)?
        .verb_group(Some(lingua::mcl::Tense::Future), None, lingua::mcl::Modality::None)
        .said_by(Np::Addressee);
    Some(crate::speech::default_tongue().realize(&say.plan(), &LanguageContext::everything()).text)
}

/// "Did you kill the boar?": what the resident asks of one who agreed to its request.
pub fn check_text(r: &crate::request::Request, other: PersonId, me: PersonId) -> Option<String> {
    let say = deed_say(r.deed_by(other).message(), me, Act::AskIf)?
        .verb_group(Some(lingua::mcl::Tense::Past), None, lingua::mcl::Modality::None);
    Some(crate::speech::default_tongue().realize(&say.plan(), &LanguageContext::everything()).text)
}

/// What `me` has to say of what the other owes or agreed to, when it is time: a duty of the other to `me` that has stood
/// over a day first, else a request `me` posted that the other agreed to do. `None` when there is nothing.
pub fn need_of(me: PersonId, other: PersonId, duties: &crate::norms::Duties, g: &Ground, now: GameTime) -> Option<Kind> {
    if let Some(d) = duties.between(me, other).into_iter().find(|d| d.debtor == other && d.creditor == me && now.since(d.made) > GameTime::DAY) {
        return Some(Kind::Remind(d.id));
    }
    use crate::report::Answer;
    g.requests.iter()
        .find(|r| r.open() && r.author == me && r.terms.iter().any(|t| t.taker == other && t.answer == Answer::Agree))
        .map(|r| Kind::Check(r.id))
}
