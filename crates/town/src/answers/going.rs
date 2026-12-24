//! Movement, seeing, reaching and being allowed (rows 1 to 9 of the contract `family-questions.md`; packet P32c).
//!
//! Going is not arriving, and the next stop is an expectation said with `Certainty::Think`. Seeing, reaching and
//! being allowed are three answers; here the question names one of them and the answer gives that one only.
//! Evidence: `movement`, `reach`. Nothing here writes.

use lingua::say::{Np, Say};
use lingua::acts::Act;
use lingua::concepts::Concept as C;
use lingua::marks::Certainty;
use lingua::mcl::{Modality, Tense};
use world::things::ThingId;

use super::families::{cannot_say, np_person, np_place, Ask, Event, Reply, Who};
use super::movement::{self, Seen, State};
use super::reach::{self, Answer, Target};
use super::when;

/// The rows with no negation above them. `None` when the event is not one of rows 1 to 7.
pub(super) fn answer(a: &Ask, e: &Event) -> Option<Reply> {
    if e.negated {
        return None;
    }
    let agent = e.who(a, mcl_role::AGENT);
    // Look-alike of 1 to 3: "Where is Yora going?" has a third person as agent and is not these rows.
    // what was done and what is done as a habit are the resident's life and round, not where it walks now
    if e.is("Go") && agent == Who::Me && !e.has(mcl_role::THEME) && e.attrs.modality == Modality::None && !e.past() && e.attrs.aspect != Some(lingua::mcl::Aspect::Habit) {
        return going(a, e);
    }
    // Look-alike of 4: "Where did Yora see me?" has a third person as agent.
    let done = e.past() || e.attrs.aspect == Some(lingua::mcl::Aspect::Done);
    if e.is("See") && agent == Who::Me && done && e.m.act == lingua::mcl::Act::AskIf && !e.has(mcl_role::PLACE) {
        return seen_asked(a, e);
    }
    if e.is("See") && agent == Who::Me && e.past() {
        return last_seen(a, e);
    }
    // Row 6. Look-alike: "Can you see me?" has a person as theme, not a kind or a thing.
    if e.is("See") && agent == Who::Me && e.attrs.modality == Modality::Can {
        return can_see(a, e);
    }
    // Row 7. Look-alike: "May I take the axe?" has the asker as agent: a request, not this.
    if e.is("Take") && agent == Who::Me && e.attrs.modality == Modality::Can {
        return can_reach(a, e);
    }
    // Row 5. Look-alikes: "Is Yora a baker?" has no place; "Are you here?" has the one asked as theme.
    if e.is("Be") && !e.has(mcl_role::QUALITY) && here_place(e) {
        return is_here(a, e);
    }
    None
}

/// Row 9 under a `Not`: "Is the chest open?" is `Not(Be Shut)` and is said with the word for open.
pub(super) fn answer_negated(a: &Ask, e: &Event) -> Option<Reply> {
    // Look-alike: "Is the chest not shut?" would be the same message; both are answered as "open".
    if !(e.is("Be") && e.has(mcl_role::QUALITY)) {
        return None;
    }
    let quality = e.node(mcl_role::QUALITY)?;
    let shut = matches!(quality, lingua::mcl::Node::En(lingua::mcl::Ent::Desc { concept, .. }) if lingua::mcl::legend::name_of(*concept) == "Shut");
    if !shut {
        return None;
    }
    let target = target_of(a, &e.who(a, mcl_role::THEME))?;
    let Target::Thing(id) = target else { return None };
    let concept = thing_concept(a, id)?;
    match reach::shut(a.me, target, a.g) {
        // The thing is seen shut: it is not open.
        Some(true) => Reply::of(Say::new(Act::Assert, C::Open).thing(Np::The(concept)).negated(true).register(a.reg)),
        Some(false) => Reply::of(Say::new(Act::Assert, C::Open).thing(Np::The(concept)).register(a.reg)),
        // Not seen, or not a thing with a lid: nothing is known of it.
        None => unsure(a, C::See, Some(Np::The(concept))),
    }
}

/// The three words of the reach question: "I can't tell." with a thing named, never a guess.
fn unsure(a: &Ask, pred: C, thing: Option<Np>) -> Option<Reply> {
    let mut s = Say::new(Act::Assert, pred).agent(Np::Speaker).negated(true).certainty(Certainty::DontKnow).register(a.reg);
    if let Some(t) = thing {
        s = s.thing(t);
    }
    Reply::of(s)
}

fn going(a: &Ask, e: &Event) -> Option<Reply> {
    let goal = e.who(a, mcl_role::GOAL);
    // Row 2: "next" is the future tense.
    if e.future() && goal == Who::Asked {
        return next_stop(a);
    }
    // Row 1, "Where are you going?", stays with the older answer (`answers::own`): it keeps what is private and
    // leaves the place to ask about.
    if goal == Who::Asked {
        return None;
    }
    let trip = movement::own(a.me, a.g, a.now);
    match goal {
        // Row 3: to this place. Walking to it says yes; going elsewhere says where; not going says no.
        Who::Place(_) | Who::Kind(_) => {
            let wanted = match &goal {
                Who::Place(p) => Some(vec![kernel::PlaceId(*p)]),
                Who::Kind(c) => {
                    let kinds = crate::concepts::place_kinds_of_mcl(*c);
                    (!kinds.is_empty()).then(|| {
                        let world = a.g.sim.world();
                        world.places.iter().filter(|p| crate::answers::place::is_of_mcl(world, p, kinds, *c)).map(|p| p.id).collect::<Vec<_>>()
                    })
                }
                _ => None,
            };
            let Some(wanted) = wanted else { return cannot_say(a) };
            match trip {
                Some(t) if t.state == State::Walking && (wanted.contains(&t.to) || !home(a, t.to)) =>
                    Reply::of(heading(a, np_place(a, t.to)?)),
                _ => Reply::of(Say::new(Act::Assert, C::Go).agent(Np::Speaker).negated(true).ongoing().register(a.reg)),
            }
        }
        _ => None,
    }
}

/// Whether a place is a home or a farm, which is not told unasked.
pub(super) fn home(a: &Ask, p: kernel::PlaceId) -> bool {
    a.g.sim.world().places.get(p.index()).is_none_or(|q| matches!(q.kind, world::PlaceKind::Home | world::PlaceKind::Farm))
}

fn heading(a: &Ask, to: Np) -> Say {
    Say::new(Act::Assert, C::Go).agent(Np::Speaker).place(to).ongoing().register(a.reg)
}

/// Row 2: where the round takes the resident next. An expectation, not a fact about the future.
fn next_stop(a: &Ask) -> Option<Reply> {
    let Some((place, due)) = movement::next(a.me, a.g, a.now).filter(|&(p, _)| !home(a, p) || a.g.sim.world().people.get(a.me.index()).is_some_and(|me| me.home == p)) else { return cannot_say(a) };
    let mut s = Say::new(Act::Assert, C::Be).agent(Np::Speaker).place(np_place(a, place)?)
        .verb_group(Some(Tense::Future), None, Modality::Should).certainty(Certainty::Think).register(a.reg);
    if due.day() != a.now.day() {
        if let Some(t) = when::day_word(due.day(), a.now) {
            s = s.time(t);
        }
    }
    Reply::of(s)
}

/// Row 4: where the resident last saw a person, from what it remembers seeing.
fn last_seen(a: &Ask, e: &Event) -> Option<Reply> {
    if e.who(a, mcl_role::PLACE) != Who::Asked {
        return None;
    }
    let whom = match e.who(a, mcl_role::THEME) {
        Who::Person(p) => p,
        Who::Asker => a.asker,
        _ => return None,
    };
    let seen = a.memory.and_then(|m| movement::remembered(a.me, whom, m, a.now));
    let Some(Seen::Remembered { place, at, .. }) = seen else {
        return Reply::of(Say::new(Act::Assert, C::See).agent(Np::Speaker).thing(np_person(a, whom)?).negated(true)
            .certainty(Certainty::DontKnow).register(a.reg));
    };
    let mut s = Say::new(Act::Assert, C::See).agent(Np::Speaker).thing(np_person(a, whom)?).register(a.reg);
    if let Some(p) = place {
        s = s.place(np_place(a, kernel::PlaceId(p.0))?);
    }
    if let Some(t) = when::day_word(at.day(), a.now) {
        s = s.time(t);
    }
    Reply::of(s)
}

/// "Have you seen the hunter today?": from its own sights of that person, or of the one of that trade it knows; else no.
fn not_known_day(a: &Ask) -> Option<Reply> {
    Reply::of(Say::bare(Act::Assert).certainty(Certainty::DontKnow).register(a.reg))
}

fn seen_asked(a: &Ask, e: &Event) -> Option<Reply> {
    let whom = match e.who(a, mcl_role::THEME) {
        Who::Person(p) => p,
        // a thing of no kind of its own: nothing of it was seen
        Who::Kind(c) if lingua::mcl::legend::name_of(c) == "Thing" => return Reply::of(Say::bare(Act::Refuse).register(a.reg)),
        Who::Kind(c) => {
            let trades = crate::concepts::trades_of_mcl(c);
            let known = a.g.sim.world().people.iter()
                .find(|p| p.id != a.me && trades.contains(&p.trade.as_str()) && a.g.soc.minds.relation(a.me, p.id).familiarity > 0);
            match known {
                Some(p) => p.id,
                // a trade nobody it knows holds
                None => return Reply::of(Say::new(Act::Assert, C::Know).agent(Np::Speaker).patient(Np::A(lingua::concepts::from_mcl(c)?)).negated(true).register(a.reg)),
            }
        }
        _ => return None,
    };
    // the day asked: today or yesterday; of another day, or with no memory or no sight of that day, it is not known
    let day = match e.node(lingua::mcl::Role::Time) {
        None => None,
        Some(lingua::mcl::Node::En(lingua::mcl::Ent::Desc { concept, .. })) => match lingua::mcl::legend::name_of(*concept) {
            "Today" => Some(a.now.day()),
            "Yesterday" => Some(a.now.day().checked_sub(1)?),
            _ => return not_known_day(a),
        },
        _ => return not_known_day(a),
    };
    let Some(memory) = a.memory else { return not_known_day(a) };
    let Some(Seen::Remembered { place, at, .. }) = movement::remembered(a.me, whom, memory, a.now) else {
        return if day.is_none() || day == Some(a.now.day()) { Reply::of(Say::bare(Act::Refuse).register(a.reg)) } else { not_known_day(a) };
    };
    if day.is_some_and(|d| d != at.day()) {
        // nothing of it seen today; of another day only the last sight is held, so no more is known
        return if day == Some(a.now.day()) { Reply::of(Say::bare(Act::Refuse).register(a.reg)) } else { not_known_day(a) };
    }
    let mut s = Say::new(Act::Assert, C::See).agent(Np::Speaker).thing(np_person(a, whom)?).register(a.reg);
    if let Some(p) = place {
        s = s.place(np_place(a, kernel::PlaceId(p.0))?);
    }
    if let Some(t) = when::day_word(at.day(), a.now) {
        s = s.time(t);
    }
    Reply::of(s)
}
/// Row 5: is the person here, as the resident sees it now. Seeing is not knowing: "I can't see Yora" is not "no".
fn is_here(a: &Ask, e: &Event) -> Option<Reply> {
    let Who::Person(whom) = e.who(a, mcl_role::THEME) else { return None };
    let name = np_person(a, whom)?;
    match movement::of(a.me, whom, a.g, a.now) {
        Seen::Here | Seen::Walking { .. } => Reply::of(Say::new(Act::Assert, C::See).agent(Np::Speaker).thing(name).register(a.reg)),
        _ => Reply::of(Say::new(Act::Assert, C::See).agent(Np::Speaker).thing(name).negated(true).register(a.reg)),
    }
}

/// The thing or place a slot means: a thing by id, else the first thing of that kind the resident sees (by id), else
/// the first of that kind by id.
fn target_of(a: &Ask, who: &Who) -> Option<Target> {
    match who {
        Who::Thing(t) => Some(Target::Thing(ThingId(*t))),
        Who::Place(p) => Some(Target::Place(kernel::PlaceId(*p))),
        Who::Kind(c) => {
            let kind = crate::reply::kind_of(lingua::concepts::from_mcl(*c)?)?;
            let l = a.g.living?;
            let ids: Vec<ThingId> = l.things.ids().into_iter().filter(|&id| l.things.get(id).is_some_and(|t| t.kind == kind)).collect();
            let seen = ids.iter().copied().find(|&id| reach::reach(a.me, a.asker, Target::Thing(id), a.g).seen == Answer::Yes);
            seen.or_else(|| ids.first().copied()).map(Target::Thing)
        }
        _ => None,
    }
}

fn thing_concept(a: &Ask, id: ThingId) -> Option<C> {
    let kind = a.g.living?.things.get(id)?.kind;
    crate::reply::concept_of(kind)
}

fn subject(a: &Ask, e: &Event) -> Option<(Target, Np)> {
    let who = e.who(a, mcl_role::THEME);
    let target = target_of(a, &who)?;
    let np = match target {
        Target::Thing(id) => Np::The(thing_concept(a, id)?),
        Target::Place(p) => np_place(a, p)?,
    };
    Some((target, np))
}

/// Row 6: only the seeing answer.
fn can_see(a: &Ask, e: &Event) -> Option<Reply> {
    let (target, np) = subject(a, e)?;
    let r = reach::reach(a.me, a.asker, target, a.g);
    let can = |s: Say| s.verb_group(None, None, Modality::Can).register(a.reg);
    match r.seen {
        Answer::Yes => Reply::of(can(Say::new(Act::Assert, C::See).agent(Np::Speaker).thing(np))),
        Answer::No => Reply::of(can(Say::new(Act::Assert, C::See).agent(Np::Speaker).thing(np).negated(true))),
        Answer::Unknown => unsure(a, C::See, Some(np)),
    }
}

/// Row 7: only the reach answer. It is not leave: "May I take the axe?" stays a request.
fn can_reach(a: &Ask, e: &Event) -> Option<Reply> {
    let (target, np) = subject(a, e)?;
    let r = reach::reach(a.me, a.asker, target, a.g);
    let can = |s: Say| s.verb_group(None, None, Modality::Can).register(a.reg);
    match r.near {
        Answer::Yes => Reply::of(can(Say::new(Act::Assert, C::Take).agent(Np::Speaker).thing(np))),
        Answer::No => Reply::of(can(Say::new(Act::Assert, C::Take).agent(Np::Speaker).thing(np).negated(true))),
        Answer::Unknown => unsure(a, C::Take, Some(np)),
    }
}

/// Row 40, "Are you waiting for someone?".
pub(super) fn waiting(a: &Ask, whom: Option<kernel::PersonId>) -> Option<Reply> {
    super::social::waiting(a, whom)
}

/// Row 42, "Why did you walk away?".
pub(super) fn why_left(a: &Ask) -> Option<Reply> {
    super::social::why_left(a)
}

/// The ids of the roles used above, so a reader of the matchers sees the slot, not a bare enum path.
mod mcl_role {
    use lingua::mcl::Role;
    pub(super) const AGENT: Role = Role::Agent;
    pub(super) const THEME: Role = Role::Theme;
    pub(super) const GOAL: Role = Role::Goal;
    pub(super) const PLACE: Role = Role::Place;
    pub(super) const QUALITY: Role = Role::Quality;
}

/// Whether the place of the event is the place of the talk ("here"): the message holds a known place there.
fn here_place(e: &Event) -> bool {
    matches!(e.node(mcl_role::PLACE), Some(lingua::mcl::Node::En(lingua::mcl::Ent::Desc { concept, given: true, .. }))
        if lingua::mcl::legend::name_of(*concept) == "Place")
}

/// Whether the event is of this family's rows (rows 1 to 7 and 9): said by the concept and the roles of the message,
/// not by what the evidence holds, so a question of the family that got no answer is told from one that is not.
pub(super) fn mine(e: &Event) -> bool {
    if e.negated {
        return e.is("Be") && e.has(mcl_role::QUALITY);
    }
    (e.is("Go") && e.is_me(mcl_role::AGENT) && !e.has(mcl_role::THEME) && e.attrs.modality == Modality::None)
        || ((e.is("See") || e.is("Take")) && e.is_me(mcl_role::AGENT))
        || (e.is("Be") && e.has(mcl_role::PLACE) && !e.has(mcl_role::QUALITY))
}
