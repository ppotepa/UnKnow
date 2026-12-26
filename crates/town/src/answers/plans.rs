//! What the resident will do tomorrow (packet O3): "What do you do tomorrow?", "What will you do tomorrow?",
//! "Where will you be tomorrow morning?", "Do you work tomorrow?". Asked in `reply.rs` before the families of events,
//! for the player's lines with the intent switch on.
//!
//! The answer comes from what the resident holds, the first source that has something for that day:
//! 1. a request whose terms it took up and agreed to ("I will kill the boar.");
//! 2. a loan it has to give back to the asker (the thing, "I will give you the loaf.");
//! 3. the routine of its day: the longest waking slot of the day, or of the part of it asked for ("I will work at
//!    Woldley Farm tomorrow."). The routine is the same every day, so the day asked does not change it.
//!
//! Not a source: the tasks of the chain (`tasks::known`) carry the deed and not its thing, so a line from them would
//! say only "I will bring something."; and the resident's own spoken promises are recorded nowhere
//! (`speech/obligations.rs`). Nothing is invented: with no source the answer is "I don't know."
use kernel::{PersonId, PlaceId};
use lingua::say::{Np, Say};
use lingua::acts::Act;
use lingua::concepts::Concept as C;
use lingua::marks::{Certainty, Register, Time};
use lingua::speech_plan::SpeechPlan;
use lingua::mcl::{legend, Act as MAct, Ent, Message, Modality, Node, Role, Tense};
use world::{Activity, Person, Who};

use super::families::{Debt, DebtKind, DebtState};
use super::{when, Said};
use crate::report::Answer;
use crate::reply::Trade;
use crate::speech::Ground;

pub(crate) struct Ask<'a> {
    pub me: PersonId,
    pub asker: PersonId,
    pub reg: Register,
    pub g: &'a Ground<'a>,
    pub tr: &'a Trade<'a>,
}

/// The part of a day a question names, as minutes of the day.
pub(crate) fn part_range(name: &str) -> Option<(u16, u16)> {
    match name {
        "Morning" => Some((300, 660)),
        "Afternoon" => Some((660, 1020)),
        "Evening" => Some((1020, 1260)),
        "Night" => Some((1260, 1440)),
        _ => None,
    }
}

fn desc_name(m: &Message, role: Role) -> Option<&'static str> {
    let Some(Node::Ev { roles, .. }) = m.nodes.first() else { return None };
    let (_, id) = roles.iter().find(|(r, _)| *r == role)?;
    match m.nodes.get(usize::from(id.0)) {
        Some(Node::En(Ent::Desc { concept, .. })) => Some(legend::name_of(*concept)),
        _ => None,
    }
}

/// The part of the day the line names ("tomorrow morning": the reader gives it as the time, or as a quality of the
/// tomorrow), if any.
pub(crate) fn part_of(m: &Message) -> Option<(u16, u16)> {
    [Role::Time, Role::Quality].into_iter().find_map(|r| desc_name(m, r).and_then(part_range))
}

fn desc_concept(m: &Message, role: Role) -> Option<lingua::mcl::Concept> {
    let Some(Node::Ev { roles, .. }) = m.nodes.first() else { return None };
    let (_, id) = roles.iter().find(|(r, _)| *r == role)?;
    match m.nodes.get(usize::from(id.0)) {
        Some(Node::En(Ent::Desc { concept, .. })) => Some(*concept),
        _ => None,
    }
}

/// The day the line names: tomorrow, or a day of the week (the Time role of the legend), said back as it was named.
pub(crate) fn day_named(m: &Message) -> Option<Time> {
    if [Role::Time, Role::Quality].into_iter().any(|r| desc_name(m, r) == Some("Tomorrow")) {
        return Some(Time::Tomorrow);
    }
    let past = matches!(m.nodes.first(), Some(Node::Ev { attrs, .. }) if matches!(attrs.tense, Some((Tense::Past, _))));
    let named = |name| !past && [Role::Time, Role::Quality].into_iter().any(|r| desc_name(m, r) == Some(name));
    let ahead = matches!(m.nodes.first(), Some(Node::Ev { attrs, .. }) if matches!(attrs.tense, Some((Tense::Future, _))));
    if ahead && (named("Morning") || named("Afternoon")) {
        return Some(Time::Today);
    }
    if named("Night") || (ahead && named("Evening")) {
        return Some(Time::Tonight);
    }
    if named("Today") {
        return Some(Time::Today);
    }
    // "What will you do now?": the rest of this day
    let untimed = matches!(m.nodes.first(), Some(Node::Ev { concept, roles, .. }) if legend::name_of(*concept) == "Do" && !roles.iter().any(|(r, _)| *r == Role::Time));
    if ahead && (untimed || named("Now")) {
        return Some(Time::Today);
    }
    let day = [Role::Time, Role::Quality].into_iter().find_map(|r| desc_concept(m, r))?;
    let day = lingua::concepts::from_mcl(day).filter(|c| when::weekday_index(*c).is_some())?;
    Some(Time::Weekday(day))
}

/// A question to the resident about what it does or where it is tomorrow (or on a day of the week): the event is
/// doing, being somewhere or working, and the one it asks of is the addressee.
pub(crate) fn asks(m: &Message) -> bool {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return false };
    // what was is no plan
    let past = matches!(attrs.tense, Some((lingua::mcl::Tense::Past, _)));
    if !matches!(m.act, MAct::AskWh | MAct::AskIf) || attrs.negative || past || day_named(m).is_none() {
        return false;
    }
    let who = |r: Role| {
        let (_, id) = roles.iter().find(|(x, _)| *x == r)?;
        m.nodes.get(usize::from(id.0))
    };
    let asked = |n: Option<&Node>| matches!(n, Some(Node::En(Ent::Asked)));
    match legend::name_of(*concept) {
        "Do" => m.act == MAct::AskWh && matches!(who(Role::Agent), Some(Node::En(Ent::Addressee))) && asked(who(Role::Theme)),
        // "Where will you be?", and "Will you be here?": where the routine has them then is the answer to both.
        "Be" => matches!(who(Role::Theme), Some(Node::En(Ent::Addressee)))
            && match m.act {
                MAct::AskWh => asked(who(Role::Place)),
                _ => who(Role::Place).is_some() && who(Role::Quality).is_none(),
            },
        "Labour" => matches!(who(Role::Agent), Some(Node::En(Ent::Addressee))),
        _ => false,
    }
}

/// The slot that takes the most minutes of the range among the waking ones: its activity and place. The first of
/// equals wins. A range slept through is the sleep, and the place where they sleep. None for an empty range only.
pub(crate) fn longest(p: &Person, (from, to): (u16, u16)) -> Option<(Activity, PlaceId)> {
    let mut waking: Vec<((Activity, PlaceId), u32)> = Vec::new();
    let mut asleep: Vec<((Activity, PlaceId), u32)> = Vec::new();
    for minute in from..to {
        let s = p.slot_at(minute);
        let tally = if s.activity == Activity::Sleep { &mut asleep } else { &mut waking };
        match tally.iter_mut().find(|(k, _)| *k == (s.activity, s.place)) {
            Some((_, n)) => *n += 1,
            None => tally.push(((s.activity, s.place), 1)),
        }
    }
    let tally = if waking.is_empty() { asleep } else { waking };
    let mut best: Option<((Activity, PlaceId), u32)> = None;
    for t in tally {
        if best.is_none_or(|b| t.1 > b.1) {
            best = Some(t);
        }
    }
    best.map(|b| b.0)
}

fn future(s: Say) -> Say {
    s.verb_group(Some(Tense::Future), None, Modality::None)
}

/// 1. The deed of a request it agreed to take up.
fn promised(a: &Ask) -> Option<Say> {
    let r = a.g.requests.iter().find(|r| r.open() && r.terms.iter().any(|t| t.taker == a.me && t.answer == Answer::Agree))?;
    let gist = r.want.gist();
    match (gist.verb, gist.patient) {
        ("Kill", Who::Beast(b)) if b == world::social::beast::BOAR => {
            Some(future(Say::new(Act::Assert, C::Kill).agent(Np::Speaker).patient(Np::The(C::Boar))))
        }
        _ => None,
    }
}

/// 2. A loan it has to give back to the one asking.
fn to_give_back(a: &Ask, debts: &[Debt]) -> Option<Say> {
    let d = debts.iter().find(|d| d.kind == DebtKind::Loan && d.by == a.me && d.to == a.asker && d.state != DebtState::Kept)?;
    let thing = lingua::concepts::from_mcl(d.what?)?;
    Some(future(Say::new(Act::Assert, C::Give).agent(Np::Speaker).patient(Np::Addressee).thing(Np::The(thing))))
}

/// What one slot of a routine says of the speaker, in the present: "I work at Woldley Farm.". With `kinds` a sleep, a
/// meal and a stay are said as themselves ("I eat at the inn."); without it every slot but work is "I am at ...".
pub(crate) fn at_slot(activity: Activity, place: &world::Place, kinds: bool) -> Say {
    let at = Np::site(place.name.clone(), place.id.0);
    let pred = match (activity, kinds) {
        (Activity::Work, _) => C::WorkV,
        (Activity::Sleep, true) => C::Sleep,
        (Activity::Meal, true) => C::Eat,
        (Activity::Home, true) => C::Stay,
        _ => C::Be,
    };
    Say::new(Act::Assert, pred).agent(Np::Speaker).place(at)
}

/// 3. The routine.
fn routine(a: &Ask, m: &Message) -> Option<Say> {
    let world = a.g.sim.world();
    let p = world.people.get(a.me.index())?;
    let (activity, place) = longest(p, part_of(m).unwrap_or((0, 1440)))?;
    let say = at_slot(activity, world.place(place), false);
    Some(future(say).time(day_named(m)?))
}

pub(crate) fn reply(a: &Ask, m: &Message) -> Option<SpeechPlan> {
    if !asks(m) {
        return None;
    }
    let being = matches!(m.nodes.first(), Some(Node::Ev { concept, .. }) if legend::name_of(*concept) == "Be");
    // a question of where one will be is not answered by a deed or a debt
    let say = if being { routine(a, m) } else { promised(a).or_else(|| to_give_back(a, a.tr.debts)).or_else(|| routine(a, m)) };
    Some(match say {
        Some(s) => s.certainty(Certainty::Sure).register(a.reg).said(),
        None => Say::bare(Act::Assert).certainty(Certainty::DontKnow).register(a.reg).said(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use world::{Params, Slot};

    fn msg(text: &str) -> Message {
        Message::parse(text).unwrap()
    }

    const DO: &str = "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Do agent:n1 theme:n2 time:n3 t:fut | n1 En addressee | n2 En asked | n3 En D Tomorrow";
    const BE: &str = "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 place:n2 time:n3 quality:n4 t:fut | n1 En addressee | n2 En asked | n3 En D Morning | n4 En D Tomorrow";
    const WORK: &str = "mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Labour agent:n1 time:n2 | n1 En addressee | n2 En D Tomorrow";

    #[test]
    fn the_lines_about_tomorrow_are_the_plans_and_the_rest_is_not() {
        for text in [DO, BE, WORK] {
            assert!(asks(&msg(text)), "{text}");
        }
        assert_eq!(part_of(&msg(BE)), Some((300, 660)));
        let today = "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Do agent:n1 theme:n2 | n1 En addressee | n2 En asked";
        let other = "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Do agent:n1 theme:n2 time:n3 | n1 En speaker | n2 En asked | n3 En D Tomorrow";
        let said = "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Labour agent:n1 time:n2 | n1 En addressee | n2 En D Tomorrow";
        for text in [today, other, said] {
            assert!(!asks(&msg(text)), "{text}");
        }
    }

    #[test]
    fn a_day_of_the_week_is_named_back_as_the_line_names_it() {
        const MON: &str = "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Do agent:n1 theme:n2 time:n3 t:fut | n1 En addressee | n2 En asked | n3 En D Monday";
        assert!(asks(&msg(MON)), "a day of the week is a plan's day");
        assert!(matches!(day_named(&msg(MON)), Some(Time::Weekday(C::Monday))));
        assert!(matches!(day_named(&msg(DO)), Some(Time::Tomorrow)));
    }

    #[test]
    fn the_longest_waking_slot_is_the_answer_and_a_sleeper_is_where_they_sleep() {
        let world = genesis::generate(&Params { seed: 1, ..Params::default() });
        let mut p = world.people[0].clone();
        let (home, work) = (p.home, p.work);
        p.routine = vec![
            Slot { minute: 0, activity: Activity::Sleep, place: home },
            Slot { minute: 360, activity: Activity::Home, place: home },
            Slot { minute: 480, activity: Activity::Work, place: work },
            Slot { minute: 1080, activity: Activity::Social, place: home },
            Slot { minute: 1320, activity: Activity::Sleep, place: home },
        ];
        assert_eq!(longest(&p, (0, 1440)), Some((Activity::Work, work)));
        assert_eq!(longest(&p, (300, 660)), Some((Activity::Work, work)));
        // A part slept through is the sleep, and the place where they sleep.
        assert_eq!(longest(&p, (0, 360)), Some((Activity::Sleep, home)), "asleep");
        p.routine = vec![Slot { minute: 0, activity: Activity::Sleep, place: home }];
        assert_eq!(longest(&p, (0, 1440)), Some((Activity::Sleep, home)));
        assert_eq!(longest(&p, (700, 700)), None, "an empty range");
        // A traveller is at one place all day: the longest slot is the one it has.
        p.routine = vec![Slot { minute: 0, activity: Activity::Errand, place: work }];
        assert_eq!(longest(&p, (0, 1440)), Some((Activity::Errand, work)));
    }
}
