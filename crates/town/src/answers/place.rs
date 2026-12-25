//! Questions about places, answered from what the listener knows (docs/lingua.md
//! 13.6 for the answer, 13.7 for what is held): where a place or a person is, where one can sleep
//! or eat, where one is, what this place is called. Nothing is read from the world but what the
//! listener stands in and sees; every other place comes from what a resident of the town knows
//! (the public places, their own home and work, those of the people they have met) or from a
//! claim they hold (where someone was, and when).
//!
//! 5L3b: "How far is the inn?" and "Is the inn far?" are read (the quality `Far`, the concept `Distance`) and
//! answered from the map: the larger of the tile differences between where the asker stands and the place's
//! door is "near" up to `NEAR` tiles, "a short walk" up to `WALK`, "far" beyond; an asker who stands nowhere the
//! town knows, or a place the listener does not know ("it" names none), is "I don't know.".
//!
//! 5L3c: "What is this place called?" and "What is the inn called?" are read as the `Name` of the place (the
//! thing asked, the place its owner) and answered with the place's name; "Is there an inn nearby?" is read as
//! an inn and the quality `Near` and answered from the map as the distance is ("The inn is near.", "The inn is
//! a short walk.", "The inn is far."), so whether a place of that kind is within `NEAR` tiles of the asker is
//! told by the first of the three.
//!
//! Gaps, for the language lane: the reader gives no reading for "How do I get to..." and "Who runs..."; the
//! language has no compass concept, so an answer names the place and does not say in which direction it lies.
use kernel::{GameTime, PersonId, PlaceId};
use super::Said;
use lingua::say::{Np, Say};
use lingua::acts::{Act, Wh};
use lingua::concepts::Concept;
use lingua::marks::{Certainty, Det, Quality, Register, Time};
use lingua::say::Arg;
use lingua::speech_plan::{Content, SpeechPlan};
use world::{PlaceKind, Place, Site, Moment};

use crate::speech::Ground;

/// Sight of a person in a place answer. Handling uses shorter ranges for objects and carried goods.
const SIGHT: i32 = 6;
/// Confidence from which a held place is told as sure, and below which it is only a guess: as for any news.
use super::news::{SURE_AT, THINK_AT};

/// What the one asked is, and the moment.
pub struct Ask<'a> {
    pub me: PersonId,
    /// Who asked: the distance is told from where they stand.
    pub asker: PersonId,
    pub now: GameTime,
    pub reg: Register,
    pub g: &'a Ground<'a>,
}

/// A known destination and its bearing from a known origin, in map tiles.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Route {
    pub id: PlaceId,
    pub name: String,
    pub dx: i32,
    pub dy: i32,
    pub here: bool,
}

/// What a question wants to find.
enum Target {
    /// "Where am I?"
    Here,
    /// "What is this place called?"
    Called,
    /// "What is this town called?"
    TownCalled,
    Kind(Vec<PlaceKind>, Concept),
    Trade(&'static [&'static str], Concept),
    Person(String),
    Sleep(Time),
    Eat(Option<Concept>),
    /// "Where can I get a drink?"
    Drink,
    /// "How far is the inn?", "Is the inn far?": the distance from the asker to a kind of place.
    Distance(Arg),
}

/// Up to this many tiles from the asker, in a straight count of the larger of the two differences, a place
/// is "near"; up to `WALK` it is "a short walk"; beyond it is "far". The map is 96 tiles wide.
pub const NEAR: i32 = 10;
pub const WALK: i32 = 30;

mod target;
#[allow(unused_imports)]
use target::*;
pub(crate) use target::{is_of, is_of_mcl};

/// Whether the line is a question of this file's.
pub fn asks(act: Act, c: Option<&Content>) -> bool {
    c.is_some_and(|c| target(act, c).is_some())
}

mod beside;
pub(crate) use beside::{beside, toward};
mod town;
pub(crate) use self::town::holdings;
pub(crate) use town::reply as town_reply;

fn at(g: &Ground, who: PersonId) -> Option<world::things::Stand> {
    g.stands.iter().find(|s| s.who == who).copied()
}

pub(crate) fn dist(a: world::Pos, b: world::Pos) -> i32 {
    (a.x - b.x).abs().max((a.y - b.y).abs())
}

fn has_wide_claims(a: &Ask) -> bool {
    crate::answers::hush::held_of(&a.g.soc.minds, a.me).any(|h| h.claim.is_wide())
}

/// Workplaces of people of `trades` whom `me` actually knows when wide beliefs are seeded;
/// falls back to the unseeded `world.people` scan only when `me` holds no wide claims.
fn known_trade_works(a: &Ask, trades: &[&str]) -> Vec<PlaceId> {
    let world = a.g.sim.world();
    if !has_wide_claims(a) {
        return world.people.iter().filter(|p| trades.contains(&p.trade.as_str())).map(|p| p.work).collect();
    }
    let mut works: Vec<PlaceId> = world
        .people
        .iter()
        .filter(|p| {
            trades.contains(&p.trade.as_str())
                && (p.id == a.me || a.g.soc.minds.relation(a.me, p.id).familiarity > 0)
        })
        .map(|p| p.work)
        .collect();
    for h in crate::answers::hush::held_of(&a.g.soc.minds, a.me) {
        if !h.claim.is_wide() {
            continue;
        }
        let m = h.claim.message();
        let Some(lingua::mcl::Node::Ev { concept, roles, attrs }) = m.nodes.first() else { continue };
        if attrs.negative || lingua::mcl::legend::name_of(*concept) != "Be" {
            continue;
        }
        let matches_trade = roles.iter().any(|(r, id)| {
            *r == lingua::mcl::Role::Quality
                && matches!(
                    m.nodes.get(usize::from(id.0)),
                    Some(lingua::mcl::Node::En(lingua::mcl::Ent::Desc { concept: tc, .. }))
                        if crate::concepts::trades_of_mcl(*tc).iter().any(|t| trades.contains(t))
                )
        });
        if matches_trade {
            for (r, id) in roles {
                if *r == lingua::mcl::Role::Place {
                    if let Some(lingua::mcl::Node::En(lingua::mcl::Ent::Place(pid))) = m.nodes.get(usize::from(id.0)) {
                        works.push(PlaceId(*pid));
                    }
                }
            }
        }
    }
    works.sort();
    works.dedup();
    works
}
/// Whether a place is public: everyone of the town knows where it is.
pub(super) fn public(k: PlaceKind) -> bool {
    matches!(k, PlaceKind::Tavern | PlaceKind::Store | PlaceKind::Well | PlaceKind::Square | PlaceKind::Shrine)
}

/// The place a held claim puts someone at (or near), and the day it was seen, when it says so.
fn held_place(f: &world::Gist) -> Option<(PlaceId, Option<u32>)> {
    let day = match f.time {
        Moment::Day(d) | Moment::About(d) => Some(d),
        _ => None,
    };
    match f.place {
        Site::At(p) | Site::Near(p) => Some((p, day)),
        _ => None,
    }
}

/// The places `me` knows the whereabouts of, in id order: the one they stand in, and, for a
/// resident, the public places, their own home and work, and the home and work of everyone they
/// have met; and every place a claim they hold puts someone at.
pub(crate) fn known_places(a: &Ask) -> Vec<PlaceId> {
    let g = a.g;
    let world = g.sim.world();
    let mut known: Vec<PlaceId> = Vec::new();
    if let Some(p) = at(g, a.me).and_then(|s| s.place) {
        known.push(p);
    }
    if a.me.index() < g.sim.bodies().len() {
        known.extend(world.places.iter().filter(|p| public(p.kind)).map(|p| p.id));
        if let Some(me) = world.people.get(a.me.index()) {
            known.push(me.home);
            known.push(me.work);
        }
        for p in &world.people {
            if p.id != a.me && g.soc.minds.relation(a.me, p.id).familiarity > 0 {
                known.push(p.home);
                known.push(p.work);
            }
        }
    }
    for h in g.soc.minds.all_held(a.me) {
        known.extend(held_place(h.claim.gist()).map(|(p, _)| p));
    }
    known.sort();
    known.dedup();
    known
}

/// The nearest of the known places that satisfy `ok`, from where `me` stands (the lowest id when
/// they stand nowhere the town can say).
fn nearest<'w>(a: &Ask<'w>, known: &[PlaceId], ok: impl Fn(&Place) -> bool) -> Option<&'w Place> {
    nearest_from(a, known, at(a.g, a.me).map(|s| s.tile()), ok)
}

/// The nearest known place from an explicit origin tile (the lowest id when it is absent).
fn nearest_from<'w>(a: &Ask<'w>, known: &[PlaceId], from: Option<world::Pos>, ok: impl Fn(&Place) -> bool) -> Option<&'w Place> {
    let world = a.g.sim.world();
    known
        .iter()
        .filter_map(|id| world.places.get(id.index()))
        .filter(|p| ok(p))
        .min_by_key(|p| (from.map_or(0, |t| dist(t, p.entry)), p.id))
}

/// The place a question names beside its subject ("What do you sell in the store?"): the resident's own
/// workplace when it is of that kind, else the place it stands in, else the nearest one it knows.
pub(crate) fn meant(a: &Ask, arg: &Arg) -> Option<PlaceId> {
    let world = a.g.sim.world();
    let stands = at(a.g, a.me).and_then(|s| s.place);
    match arg {
        // a place the reader bound (a pronoun or a name of the talk) is that place, when the resident knows it
        Arg::Thing { concept: Concept::Place, referent: Some(id), .. } => known_places(a).contains(&PlaceId(*id)).then_some(PlaceId(*id)),
        Arg::Name(n) => match super::site::named(a, n) {
            super::site::Named::One(id) => Some(id),
            _ => None,
        },
        Arg::Thing { concept: Concept::Place, .. } => stands,
        Arg::Thing { concept, .. } => {
            let kinds = kinds_of(*concept)?;
            let fits = |id: &PlaceId| world.places.get(id.index()).is_some_and(|p| is_of(world, p, &kinds, *concept));
            let own = world.people.get(a.me.index()).map(|p| p.work);
            own.into_iter().chain(stands).find(fits)
                .or_else(|| nearest(a, &known_places(a), |p| is_of(world, p, &kinds, *concept)).map(|p| p.id))
        }
        _ => None,
    }
}

/// What a name in a question about where a place is, or how far, stands for.
pub(crate) enum Sought {
    /// One place this resident knows, the word for its kind, and what is asked of it.
    Place { id: PlaceId, kind: Concept, query: lingua::asked::Route },
    /// The name fits several places, or a place and somebody the resident has met.
    Unsettled,
}

/// The place a question asks for by its name; none when the line asks for no name, or for one that no
/// known place has (it may still be somebody's).
pub(crate) fn sought(a: &Ask, act: Act, c: &Content) -> Option<Sought> {
    use lingua::asked::Route as Query;
    let (name, query) = match target(act, c)? {
        Target::Person(name) => (name, Query::Location),
        Target::Distance(Arg::Name(name)) => (name, Query::Distance),
        _ => return None,
    };
    let world = a.g.sim.world();
    let met = crate::hear::met(&world.people, &a.g.soc.minds, a.me)(&name).is_some_and(|id| id != a.me);
    match super::site::named(a, &name) {
        super::site::Named::None | super::site::Named::Private => None,
        super::site::Named::One(id) if !met => {
            let kind = crate::concepts::eng_of_place_kind(world.places.get(id.index())?.kind);
            Some(Sought::Place { id, kind, query })
        }
        _ => Some(Sought::Unsettled),
    }
}

mod routes;
#[allow(unused_imports)]
pub(crate) use routes::*;

/// Whether a concept is a kind of place the town can show the way to.
pub(crate) fn is_place_kind(c: Concept) -> bool {
    kinds_of(c).is_some()
}

/// The name of a place as it stands in a sentence: "the Ember Plow". The wording puts the article before a house and a
/// shrine itself (`constructions/simple/idioms.rs`).
fn said_name(place: &Place) -> String {
    match place.name.strip_prefix("The ") {
        Some(rest) => format!("the {rest}"),
        None => place.name.clone(),
    }
}

fn where_content(subject: Np, place: &Place) -> Say {
    Say::new(Act::Assert, Concept::Be).agent(subject).place(Np::Name(said_name(place)))
}

/// A kind asked, a name answered: "The inn is The Ember Plow."
fn named(subject: Np, place: &Place) -> Say {
    Say::new(Act::Assert, Concept::Be).agent(subject).thing(Np::Name(place.name.clone()))
}

/// "You can sleep at X.": an offer.
fn doing(pred: Concept, place: &Place) -> Say {
    Say::new(Act::Offer, pred).agent(Np::Addressee).place(Np::Name(place.name.clone()))
}

fn the(concept: Concept) -> Np {
    Np::The(concept)
}

/// What is told: the line, or nothing (the teller does not know). A line that names "it" (`Arg::Third(2)`,
/// which `Say` does not have yet) is a plan made as before.
type Told = Option<SpeechPlan>;

fn sure(a: &Ask, s: Say) -> Told {
    Some(s.certainty(Certainty::Sure).register(a.reg).said())
}

/// Where a person is: seen now, else the latest place a held claim puts them at.
pub(super) fn person(a: &Ask, name: &str) -> Told {
    let g = a.g;
    let known = crate::hear::met(&g.sim.world().people, &g.soc.minds, a.me);
    let who = known(name)?;
    if who == a.me {
        return None;
    }
    let world = g.sim.world();
    let subject = Np::Name(world.people.get(who.index())?.name.clone());
    // Seen now: together on one level of a building, or both out of doors, and near enough.
    if let (Some(me), Some(them)) = (at(g, a.me), at(g, who)) {
        if g.sight().together(&me, &them, SIGHT) {
            let k = match them.place.and_then(|p| world.places.get(p.index())) {
                Some(p) => where_content(subject, p),
                None => Say::new(Act::Assert, Concept::Be).agent(subject).place(the(Concept::Town)),
            };
            return sure(a, k);
        }
    }
    // Last seen: the latest claim that puts them somewhere.
    let today = a.now.day() as u32;
    let best = g
        .soc
        .minds
        .all_held(a.me)
        .into_iter()
        .filter_map(|h| {
            let f = *h.claim.gist();
            let named = f.agent == world::Who::Person(who) || f.patient == world::Who::Person(who);
            let (place, day) = held_place(&f).filter(|_| named && f.asserts())?;
            Some((day.unwrap_or(0), h.confidence.0, place, day))
        })
        .max_by_key(|&(d, c, p, _)| (d, c, std::cmp::Reverse(p)))?;
    let (_, confidence, place, day) = best;
    let place = world.places.get(place.index())?;
    let percent = u32::from(confidence) * 100 / 65_535;
    let certainty = match day {
        Some(d) if d == today && percent >= SURE_AT => Certainty::Sure,
        _ if percent >= THINK_AT => Certainty::Think,
        _ => Certainty::Guess,
    };
    let time = match day {
        Some(d) if d == today => Time::Today,
        Some(d) if d.saturating_add(1) == today => Time::Yesterday,
        _ => Time::None,
    };
    Some(where_content(subject, place).time(time).certainty(certainty).register(a.reg).said())
}

/// "I'm thirsty.": where one can drink.
pub(crate) fn drink(a: &Ask) -> Option<SpeechPlan> {
    told(a, Target::Drink, false).map(Into::into)
}

fn told(a: &Ask, t: Target, ladder: bool) -> Told {
    let g = a.g;
    let world = g.sim.world();
    let known = known_places(a);
    match t {
        Target::Drink => {
            let inn = nearest(a, &known, |p| p.kind == PlaceKind::Tavern)?;
            let mut m = lingua::mcl::Message::parse("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Drink agent:n1 place:n2 t:now m:can | n1 En addressee | n2 En name:0 | names Inn").ok()?;
            *m.names.first_mut()? = inn.name.clone();
            crate::speech::default_tongue().plan_of(&m, a.reg)
        }
        Target::Here => {
            let k = match at(g, a.me).and_then(|s| s.place).and_then(|p| world.places.get(p.index())) {
                Some(p) => where_content(Np::Addressee, p),
                None => Say::new(Act::Assert, Concept::Be).agent(Np::Addressee).place(the(Concept::Town)),
            };
            // A stranger who stands in the open does not know where that is.
            (a.me.index() < g.sim.bodies().len() || at(g, a.me).is_some_and(|s| s.place.is_some())).then_some(()).and(sure(a, k))
        }
        Target::Called => {
            let name = match at(g, a.me).and_then(|s| s.place).and_then(|p| world.places.get(p.index())) {
                Some(p) => p.name.clone(),
                None if a.me.index() < g.sim.bodies().len() => world.name.clone(),
                None => return None,
            };
            sure(a, Say::new(Act::Assert, Concept::Be).agent(Np::The(Concept::Place)).thing(Np::Name(name)))
        }
        Target::TownCalled => {
            // a resident knows the name of the town; a stranger who is not of it does not
            if a.me.index() >= g.sim.bodies().len() {
                return None;
            }
            sure(a, Say::new(Act::Assert, Concept::Be).agent(the(Concept::Town)).thing(Np::Name(world.name.clone())))
        }
        Target::Kind(kinds, concept) => {
            let p = nearest(a, &known, |p| is_of(world, p, &kinds, concept))?;
            // A place that is called by its kind ("The Well") is not named again: where it stands is said.
            if ladder && p.name.to_lowercase().trim_start_matches("the ") == format!("{concept:?}").to_lowercase() {
                let s = Say::new(Act::Assert, Concept::Be).agent(the(concept));
                return match at(g, a.asker).map(|s| dist(s.tile(), p.entry)) {
                    Some(t) if t <= NEAR => sure(a, s.quality(Quality::Near)),
                    Some(t) if t <= WALK => sure(a, s.thing(Np::Name("a short walk".to_string()))),
                    Some(_) => sure(a, s.quality(Quality::Far)),
                    None => sure(a, s.place(the(Concept::Town))),
                };
            }
            sure(a, named(the(concept), p))
        }
        Target::Trade(trades, concept) if ladder => Some(trade_where(a, concept, trades)),
        Target::Trade(trades, concept) => {
            // The place of work of someone of the trade, as far as the person and place are known.
            let works = known_trade_works(a, trades);
            let p = nearest(a, &known, |p| works.contains(&p.id))?;
            sure(a, where_content(the(concept), p))
        }
        Target::Person(name) => by_name(a, &name, false),
        Target::Distance(arg) => {
            if let Arg::Name(name) = &arg {
                return by_name(a, name, true);
            }
            // the place asked about, as far as the one asked knows it; "it" has no place the town can name
            let p = match target_of(&arg)? {
                Target::Kind(kinds, concept) => nearest(a, &known, |p| is_of(world, p, &kinds, concept))?,
                Target::Trade(trades, _) => {
                    let works = known_trade_works(a, trades);
                    nearest(a, &known, |p| works.contains(&p.id))?
                }
                _ => return None,
            };
            let from = at(g, a.asker)?.tile();
            let tiles = dist(from, p.entry);
            // "Is there an inn nearby?" names the place that is there; "Is the inn near?" says "it"
            // (`Np::Third(2)` is lossy: that plan keeps no message and goes the adapter's way)
            if let Arg::Thing { concept, det: Det::A, .. } = &arg {
                let s = Say::new(Act::Assert, Concept::Be).agent(the(*concept));
                return sure(a, if tiles <= NEAR {
                    s.quality(Quality::Near)
                } else if tiles <= WALK {
                    s.thing(Np::Name("a short walk".to_string()))
                } else {
                    s.quality(Quality::Far)
                });
            }
            let s = Say::new(Act::Assert, Concept::Be).agent(Np::Third(2));
            sure(a, if tiles <= NEAR {
                s.quality(Quality::Near)
            } else if tiles <= WALK {
                s.thing(Np::Name("a short walk".to_string()))
            } else {
                s.quality(Quality::Far)
            })
        }
        Target::Sleep(time) => sure(a, doing(Concept::Sleep, nearest(a, &known, |p| p.kind == PlaceKind::Tavern)?).time(time)),
        Target::Eat(Some(site)) => {
            let kinds = kinds_of(site)?;
            let p = nearest(a, &known, |p| kinds.contains(&p.kind) && matches!(p.kind, PlaceKind::Tavern | PlaceKind::Store))?;
            sure(a, doing(Concept::Eat, p).thing(Np::A(Concept::Meal)))
        }
        Target::Eat(None) => {
            let p = nearest(a, &known, |p| p.kind == PlaceKind::Tavern).or_else(|| nearest(a, &known, |p| p.kind == PlaceKind::Store))?;
            sure(a, doing(Concept::Eat, p))
        }
    }
}

/// A name heard in a question about where someone or something is. A person `me` has met is tried first; then a place
/// `me` knows (`site::named`). A name that fits a met person and a known place, or several known places, is asked
/// back ("Which place do you mean?"), as the ladder asks about a place; a name nobody and no place has is answered as
/// before. `distance` is "How far is X?": only a place has a distance, so a person gives no answer there.
fn by_name(a: &Ask, name: &str, distance: bool) -> Told {
    use super::site::{self, Named};
    let world = a.g.sim.world();
    let met = crate::hear::met(&world.people, &a.g.soc.minds, a.me)(name).is_some_and(|id| id != a.me);
    let which = || Some(lingua::response::Response::WhichPlace.plan(a.reg));
    match site::named(a, name) {
        Named::None if distance => None,
        Named::None => person(a, name),
        Named::Private => Some(Say::new(Act::Refuse, Concept::Say).agent(Np::Speaker).register(Register::Polite).said()),
        Named::Several(_) => which(),
        Named::One(_) if met => which(),
        Named::One(id) => {
            let p = world.places.get(id.index())?;
            let s = Say::new(Act::Assert, Concept::Be).agent(Np::Name(said_name(p)));
            match at(a.g, a.asker).map(|st| dist(st.tile(), p.entry)) {
                Some(t) if t <= NEAR => sure(a, s.quality(Quality::Near)),
                Some(t) if t <= WALK => sure(a, s.thing(Np::Name("a short walk".to_string()))),
                Some(_) => sure(a, s.quality(Quality::Far)),
                None => sure(a, s.place(the(Concept::Town))),
            }
        }
    }
}

/// The name of the inn, when the one asked knows where it is.
pub(crate) fn known_inn(a: &Ask) -> Option<String> {
    nearest(a, &known_places(a), |p| p.kind == PlaceKind::Tavern).map(|p| p.name.clone())
}

/// Where the people of a trade whom `me` knows work, nearest to the one asked; or that `me` knows none.
pub(super) fn trade_where(a: &Ask, concept: Concept, trades: &[&str]) -> SpeechPlan {
    let world = a.g.sim.world();
    let works = known_trade_works(a, trades);
    let known = if has_wide_claims(a) { Some(known_places(a)) } else { None };
    let from = at(a.g, a.me).map(|s| s.tile());
    let best = world
        .places
        .iter()
        .filter(|p| works.contains(&p.id) && known.as_ref().is_none_or(|k| k.contains(&p.id)))
        .min_by_key(|p| (from.map_or(0, |t| dist(t, p.entry)), p.id));
    match best {
        Some(p) => where_content(the(concept), p).certainty(Certainty::Sure).register(a.reg).said(),
        // None known is not none there: "I don't know where the smith is."
        None => {
            let mut k = Content::new(Concept::Be);
            k.agent = Arg::Thing { concept, det: Det::The, referent: None };
            k.place = Arg::Asked;
            crate::answers::nonanswer::not_known(Some(Say::of_content(Act::AskWh(Wh::Where), &k)), a.reg)
        }
    }
}

/// The plan of the answer to a question of this file's (`asks`), or none when it is not one. What
/// is not known is "I don't know."
pub fn reply(a: &Ask, act: Act, c: &Content) -> Option<SpeechPlan> {
    reply_with(a, act, c, false)
}

/// As `reply`; with `ladder` a trade that exists gives its place and one that does not is said not to be known, and a
/// place named by its own kind is placed from the asker.
pub fn reply_with(a: &Ask, act: Act, c: &Content, ladder: bool) -> Option<SpeechPlan> {
    let t = target(act, c)?;
    // What the asker may do is offered ("You can sleep at ..."; `doing`); the rest is asserted.
    Some(told(a, t, ladder).unwrap_or_else(|| crate::answers::nonanswer::not_known(None, a.reg)))
}

#[cfg(test)]
mod tests;
