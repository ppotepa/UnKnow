//! Making and care (rows 17, 18, 20, 21, 23, 24 and 25 of the contract `family-questions.md`; packet P32c).
//!
//! That it could make bread is not that it makes or made bread: what it makes now is `making::now_making` (the engine's
//! runs), what it made today is `making::made` (its own memory only), what a recipe needs is the recipe. Rows 19
//! ("Can you make bread?"), 22 ("Are you hungry?") stay with the older path, and tiredness is left to it too
//! (`wellbeing::rest` is Unknown).

use kernel::PersonId;
use lingua::say::{Np, Say};
use lingua::acts::Act;
use lingua::concepts::Concept as C;
use lingua::marks::Certainty;
use lingua::mcl::{legend, Aspect, Ent, Modality, Node, Op, Role};
use world::things::Kind;

use super::families::{cannot_say, np_person, Ask, Event, Reply, Who};
use super::making::{self, Product, State, Task};
use super::wellbeing::{self, What};
use super::when;
use crate::ledger::Recipe;

/// The most things one answer names.
const NAMED: usize = 2;

fn concept(kind: Kind) -> Option<C> {
    crate::reply::concept_of(kind)
}

/// Whether a slot holds the description named (the legend's name), as "today" or "hurt".
fn desc_is(e: &Event, role: Role, name: &str) -> bool {
    matches!(e.node(role), Some(Node::En(Ent::Desc { concept, .. })) if legend::name_of(*concept) == name)
}

pub(super) fn answer(a: &Ask, e: &Event) -> Option<Reply> {
    if e.negated || e.who(a, Role::Agent) != Who::Me && !e.is("Be") {
        return None;
    }
    let progressive = e.attrs.aspect == Some(Aspect::Ongoing);
    // Rows 17 and 18. Look-alike: "What is Yora making?" has a third person as agent; "What did you make?" is past.
    if (e.is("Make") || e.is("Labour")) && progressive && e.who(a, Role::Theme) == Who::Asked {
        return making_now(a);
    }
    // Row 20. Look-alike: "Can you make bread?" has no source asked and is row 19 (older path).
    if e.is("Make") && e.who(a, Role::Source) == Who::Asked && e.attrs.modality == Modality::Must {
        return needs(a, e);
    }
    // Row 21. Look-alike: "Did you make anything yesterday?" names another day: not told from today's record.
    if e.is("Make") && e.past() && desc_is(e, Role::Time, "Today") {
        return made_today(a);
    }
    // Row 23. Look-alike: "When did you last sleep?" is another event.
    if e.is("Eat") && e.past() && e.who(a, Role::Time) == Who::Asked {
        return last_ate(a);
    }
    // Row 24. Look-alike: "Are you hurt?" is present and stays with the older path.
    if e.is("Be") && e.who(a, Role::Theme) == Who::Me && e.past() && desc_is(e, Role::Quality, "Hurt") {
        return hurt(a);
    }
    // Row 25. Look-alike: "Who looks after you?" has the one asked as recipient.
    if e.is("Aid") && e.who(a, Role::Recipient) == Who::Asked && e.attrs.aspect == Some(Aspect::Habit) {
        return looks_after(a);
    }
    None
}

fn not_making(a: &Ask) -> Say {
    Say::new(Act::Assert, C::Make).agent(Np::Speaker).negated(true).ongoing().register(a.reg)
}

/// Rows 17 and 18: what the engine runs for the resident now.
fn making_now(a: &Ask) -> Option<Reply> {
    let Some(work) = making::now_making(a.me, a.g, a.now) else { return cannot_say(a) };
    let say = match (work.task, &work.state) {
        (Some(Task::Recipe(r)), State::Doing) => {
            let kind = r.info().outputs.first().map(|&(k, _)| k)?;
            Say::new(Act::Assert, C::Make).agent(Np::Speaker).thing(Np::Bare(concept(kind)?)).ongoing().register(a.reg)
        }
        (Some(Task::Fell), State::Doing) => Say::new(Act::Assert, C::Cut).agent(Np::Speaker).thing(Np::Bare(C::Tree)).ongoing().register(a.reg),
        (Some(Task::Harvest), State::Doing) => Say::new(Act::Assert, C::Harvest).agent(Np::Speaker).ongoing().register(a.reg),
        // Not at it now: when it lacks something, say what.
        (_, State::Lacks(kinds)) => match kinds.iter().find_map(|&k| concept(k)) {
            Some(c) => not_making(a).link(Op::And, vec![Say::new(Act::Assert, C::Have).agent(Np::Speaker).thing(Np::Bare(c)).negated(true).register(a.reg)], None),
            None => not_making(a),
        },
        _ => not_making(a),
    };
    Reply::of(say)
}

/// Row 20: what the recipe that makes the good needs. Not what is lacking now.
fn needs(a: &Ask, e: &Event) -> Option<Reply> {
    let Who::Kind(c) = e.who(a, Role::Theme) else { return None };
    let kind = crate::reply::kind_of(lingua::concepts::from_mcl(c)?)?;
    let Some(recipe) = Recipe::ALL.into_iter().find(|r| r.info().outputs.iter().any(|&(k, _)| k == kind)) else {
        return cannot_say(a);
    };
    let wants: Vec<C> = recipe.info().inputs.iter().filter_map(|&(k, _)| concept(k)).take(NAMED).collect();
    let need = |c: C| Say::new(Act::Assert, C::Need).agent(Np::Speaker).thing(Np::Bare(c)).register(a.reg);
    match wants.as_slice() {
        [] => cannot_say(a),
        [one] => Reply::of(need(*one)),
        [first, second, ..] => Reply::of(need(*first).link(Op::And, vec![need(*second)], None)),
    }
}

/// Row 21: what its own memory holds of today's making. Without a record it tells of itself that it has made nothing.
fn made_today(a: &Ask) -> Option<Reply> {
    let Some(memory) = a.memory else { return cannot_say(a) };
    let day = u32::try_from(a.now.day()).ok()?;
    let mut done = making::made(a.me, memory, day);
    done.truncate(NAMED);
    let one = |p: Product| match p {
        Product::Made(k) => concept(k).map(|c| Say::new(Act::Assert, C::Make).agent(Np::Speaker).thing(Np::Bare(c))),
        Product::Gathered(k) => concept(k).map(|c| Say::new(Act::Assert, C::Cut).agent(Np::Speaker).thing(Np::Bare(c))),
    };
    let says: Vec<(Say, u64)> = done.into_iter().filter_map(|(p, fp)| one(p).map(|s| (s.time(lingua::marks::Time::Today).register(a.reg), fp))).collect();
    let source = says.first().map(|&(_, fp)| fp);
    let mut it = says.into_iter().map(|(s, _)| s);
    let say = match (it.next(), it.next()) {
        (Some(first), Some(second)) => first.link(Op::And, vec![second], None),
        (Some(first), None) => first,
        _ => return Reply::fixed(a, lingua::response::Response::NothingMade),
    };
    Some(Reply { plan: super::Said::said(say), source, words: None, basis: crate::basis::Basis::Unset, why: None })
}

/// Row 23: the day it last ate, from its own record. Only the day is said; the hour is not the meal's.
fn last_ate(a: &Ask) -> Option<Reply> {
    let Some((day, kind, fp)) = a.memory.and_then(|m| wellbeing::last_meal(a.me, m)) else { return cannot_say(a) };
    let mut s = Say::new(Act::Assert, C::Eat).agent(Np::Speaker).register(a.reg);
    if let Some(c) = concept(kind) {
        s = s.thing(Np::Bare(c));
    }
    s = s.time(when::day_word(u64::from(day), a.now)?);
    Some(Reply { plan: super::Said::said(s), source: Some(fp), words: None, basis: crate::basis::Basis::Unset, why: None })
}

/// Row 24: no doer is made up. The incidents held do not say who was hurt, so a held attack is not told as a hurt.
fn hurt(a: &Ask) -> Option<Reply> {
    let held = wellbeing::mishap(a.me, a.g, a.now).into_iter().any(|m| m.what == What::Attacked);
    if held {
        return cannot_say(a);
    }
    // the row is asked of the past only, and is answered of the past
    Reply::of(Say::new(Act::Assert, C::Be).agent(Np::Speaker).quality(lingua::marks::Quality::Hurt).negated(true)
        .verb_group(Some(lingua::mcl::Tense::Past), None, lingua::mcl::Modality::None).certainty(Certainty::Think).register(a.reg))
}

/// Row 25: the people of its household it provides for.
fn looks_after(a: &Ask) -> Option<Reply> {
    let people: Vec<PersonId> = wellbeing::cares_for(a.me, a.g).into_iter().take(NAMED).collect();
    let help = |p: PersonId| np_person(a, p).map(|np| Say::new(Act::Assert, C::HelpV).agent(Np::Speaker).patient(np).register(a.reg));
    match people.as_slice() {
        [] => Reply::of(Say::new(Act::Assert, C::HelpV).agent(Np::Speaker).patient(Np::Unknown).negated(true).register(a.reg)),
        [one] => Reply::of(help(*one)?),
        [first, second, ..] => Reply::of(help(*first)?.link(Op::And, vec![help(*second)?], None)),
    }
}

/// Whether the event is of this family's rows (17, 18, 20, 21, 23, 24, 25), by concept and roles only.
pub(super) fn mine(e: &Event) -> bool {
    !e.negated
        && (((e.is("Make") || e.is("Labour") || e.is("Eat") || e.is("Aid")) && e.is_me(Role::Agent))
            || (e.is("Be") && e.is_me(Role::Theme) && e.past()))
}
