//! Questions about places, answered from what the listener knows (masterplan 4S2; docs/lingua.md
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
use lingua::english::say::{Np, Say};
use lingua::english::{Act, Arg, Certainty, Concept, Content, Det, Quality, Register, SpeechPlan, Time, Utterance, Wh};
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
    /// "How far is the inn?", "Is the inn far?": the distance from the asker to a kind of place.
    Distance(Arg),
}

/// Up to this many tiles from the asker, in a straight count of the larger of the two differences, a place
/// is "near"; up to `WALK` it is "a short walk"; beyond it is "far". The map is 96 tiles wide.
pub const NEAR: i32 = 10;
pub const WALK: i32 = 30;

fn kinds_of(c: Concept) -> Option<Vec<PlaceKind>> {
    if c == Concept::Home {
        return None;
    }
    let ks = crate::concepts::place_kinds_of_mcl(c.mcl());
    (!ks.is_empty()).then(|| ks.to_vec())
}

fn trade_of(c: Concept) -> Option<&'static [&'static str]> {
    match c {
        Concept::Host | Concept::Cook => Some(&["host", "cook"]),
        Concept::Keeper | Concept::Clerk => Some(&["keeper", "clerk"]),
        Concept::Acolyte => Some(&["acolyte", "warden"]),
        Concept::Newcomer => None,
        _ => {
            let ts = crate::concepts::trades_of_mcl(c.mcl());
            (!ts.is_empty()).then_some(ts)
        }
    }
}

/// "The shop near the inn" is read as the content keeps it: the first place only, and the relation to the second is lost here,
/// so the answer is about the first (the shop), never about the inn.
fn target_of(arg: &Arg) -> Option<Target> {
    match arg {
        Arg::Name(n) => Some(Target::Person(n.clone())),
        Arg::Thing { concept, .. } => {
            kinds_of(*concept).map(|k| Target::Kind(k, *concept)).or_else(|| trade_of(*concept).map(|t| Target::Trade(t, *concept)))
        }
        _ => None,
    }
}

/// What the question wants, when it is one of this file's.
fn target(act: Act, c: &Content) -> Option<Target> {
    match act {
        Act::AskWh(Wh::Where) if c.place == Arg::Asked => match c.pred {
            Concept::Be if c.agent == Arg::Speaker => Some(Target::Here),
            Concept::Be => target_of(&c.agent),
            Concept::Sleep if c.agent == Arg::Speaker => Some(Target::Sleep(
                if c.time == Time::Tonight { Time::Tonight } else { Time::None }
            )),
            Concept::Eat if c.agent == Arg::Speaker => Some(Target::Eat(None)),
            Concept::Find if c.agent == Arg::Speaker => target_of(&c.patient).or_else(|| target_of(&c.thing)),
            _ => None,
        },
        Act::AskWh(Wh::What)
            if c.pred == Concept::Be && c.thing == Arg::Asked && matches!(c.agent, Arg::Thing { concept: Concept::Distance, .. }) =>
        {
            Some(Target::Distance(c.place.clone()))
        }
        Act::AskIf if c.pred == Concept::Eat && c.agent == Arg::Speaker && !c.neg => match c.place {
            Arg::Thing { concept: site @ (Concept::Inn | Concept::Shop), .. } => Some(Target::Eat(Some(site))),
            _ => None,
        },
        Act::AskIf if c.pred == Concept::Be && matches!(c.quality, Some(Quality::Far | Quality::Near)) => Some(Target::Distance(c.agent.clone())),
        // "What is this place called?", "What is the inn called?": the name of the place
        Act::AskWh(Wh::What) if c.pred == Concept::Name && c.thing == Arg::Asked => match &c.owner {
            Arg::Thing { concept: Concept::Place, .. } => Some(Target::Called),
            Arg::Thing { concept: Concept::Town, .. } => Some(Target::TownCalled),
            Arg::Thing { concept, .. } => kinds_of(*concept).map(|k| Target::Kind(k, *concept)),
            _ => None,
        },
        Act::AskWh(Wh::What)
            if c.pred == Concept::Be && c.thing == Arg::Asked && matches!(c.agent, Arg::Thing { concept: Concept::Place, .. }) =>
        {
            Some(Target::Called)
        }
        _ => None,
    }
}

/// Whether the line is a question of this file's.
pub fn asks(act: Act, c: Option<&Content>) -> bool {
    c.is_some_and(|c| target(act, c).is_some())
}

fn at(g: &Ground, who: PersonId) -> Option<world::things::Stand> {
    g.stands.iter().find(|s| s.who == who).copied()
}

pub(super) fn dist(a: world::Pos, b: world::Pos) -> i32 {
    (a.x - b.x).abs().max((a.y - b.y).abs())
}

fn has_wide_claims(a: &Ask) -> bool {
    a.g.soc.minds.held_of(a.me).iter().any(|h| h.claim.is_wide())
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
    for h in a.g.soc.minds.held_of(a.me) {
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
    nearest_from(a, known, at(a.g, a.me).map(|s| s.tile), ok)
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
        Arg::Name(n) => match super::site::named(a, n) {
            super::site::Named::One(id) => Some(id),
            _ => None,
        },
        Arg::Thing { concept: Concept::Place, .. } => stands,
        Arg::Thing { concept, .. } => {
            let kinds = kinds_of(*concept)?;
            let fits = |id: &PlaceId| world.places.get(id.index()).is_some_and(|p| kinds.contains(&p.kind));
            let own = world.people.get(a.me.index()).map(|p| p.work);
            own.into_iter().chain(stands).find(fits)
                .or_else(|| nearest(a, &known_places(a), |p| kinds.contains(&p.kind)).map(|p| p.id))
        }
        _ => None,
    }
}

/// What a name in a question about where a place is, or how far, stands for.
pub(crate) enum Sought {
    /// One place this resident knows, the word for its kind, and what is asked of it.
    Place { id: PlaceId, kind: Concept, query: lingua::english::dialogue::Route },
    /// The name fits several places, or a place and somebody the resident has met.
    Unsettled,
}

/// The place a question asks for by its name; none when the line asks for no name, or for one that no
/// known place has (it may still be somebody's).
pub(crate) fn sought(a: &Ask, act: Act, c: &Content) -> Option<Sought> {
    use lingua::english::dialogue::Route as Query;
    let (name, query) = match target(act, c)? {
        Target::Person(name) => (name, Query::Location),
        Target::Distance(Arg::Name(name)) => (name, Query::Distance),
        _ => return None,
    };
    let world = a.g.sim.world();
    let met = crate::hear::met(&world.people, &a.g.soc.minds, a.me)(&name).is_some_and(|id| id != a.me);
    match super::site::named(a, &name) {
        super::site::Named::None => None,
        super::site::Named::One(id) if !met => {
            let kind = crate::concepts::eng_of_place_kind(world.places.get(id.index())?.kind);
            Some(Sought::Place { id, kind, query })
        }
        _ => Some(Sought::Unsettled),
    }
}

/// Where a bearing starts: at the asker, or at the resident's own door.
fn origin(a: &Ask, from_home: bool) -> Option<(world::Pos, Option<PlaceId>)> {
    if from_home {
        if a.me.index() >= a.g.sim.bodies().len() {
            return None;
        }
        let world = a.g.sim.world();
        let home = world.people.get(a.me.index())?.home;
        return Some((world.places.get(home.index())?.entry, Some(home)));
    }
    let stand = at(a.g, a.asker)?;
    Some((stand.tile, stand.place))
}

fn bearing(place: &Place, (origin, inside): (world::Pos, Option<PlaceId>)) -> Route {
    Route {
        id: place.id,
        name: place.name.clone(),
        dx: place.entry.x - origin.x,
        dy: place.entry.y - origin.y,
        here: inside == Some(place.id),
    }
}

/// A bearing to one place, while the resident still knows it.
pub(crate) fn route_to(a: &Ask, id: PlaceId, from_home: bool) -> Option<Route> {
    let place = a.g.sim.world().places.get(id.index())?;
    if !known_places(a).contains(&id) {
        return None;
    }
    Some(bearing(place, origin(a, from_home)?))
}

/// A bearing to a place the resident can identify, from the asker or from the resident's own door.
pub(crate) fn route(a: &Ask, destination: Concept, from_home: bool) -> Option<Route> {
    let known = known_places(a);
    let (kinds, works) = match destination {
        // A forge is the smith's workplace, while an ordinary workshop may be a joinery.
        Concept::Forge => (None, Some(known_trade_works(a, &["smith"]))),
        // There is no mill place kind or mill trade in this world yet; a generic workshop is not a mill.
        Concept::Mill => return None,
        _ => {
            let kinds = kinds_of(destination);
            let works = if kinds.is_none() {
                Some(known_trade_works(a, trade_of(destination)?))
            } else {
                None
            };
            (kinds, works)
        }
    };
    let from = origin(a, from_home)?;
    let place = nearest_from(a, &known, Some(from.0), |p| {
        kinds.as_ref().is_some_and(|ks| ks.contains(&p.kind))
            || works.as_ref().is_some_and(|ps| ps.contains(&p.id))
    })?;
    Some(bearing(place, from))
}

fn where_content(subject: Np, place: &Place) -> Say {
    Say::new(Act::Assert, Concept::Be).agent(subject).place(Np::Name(place.name.clone()))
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
    // Seen now: in the same place and within sight (or both out of doors).
    if let (Some(me), Some(them)) = (at(g, a.me), at(g, who)) {
        if me.place == them.place && dist(me.tile, them.tile) <= SIGHT {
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
        Some(d) => Time::Day(d),
        None => Time::None,
    };
    Some(where_content(subject, place).time(time).certainty(certainty).register(a.reg).said())
}

fn told(a: &Ask, t: Target, ladder: bool) -> Told {
    let g = a.g;
    let world = g.sim.world();
    let known = known_places(a);
    match t {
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
            let p = nearest(a, &known, |p| kinds.contains(&p.kind))?;
            // A place that is called by its kind ("The Well") is not named again: where it stands is said.
            if ladder && p.name.to_lowercase().trim_start_matches("the ") == format!("{concept:?}").to_lowercase() {
                let s = Say::new(Act::Assert, Concept::Be).agent(the(concept));
                return match at(g, a.asker).map(|s| dist(s.tile, p.entry)) {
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
                Target::Kind(kinds, _) => nearest(a, &known, |p| kinds.contains(&p.kind))?,
                Target::Trade(trades, _) => {
                    let works = known_trade_works(a, trades);
                    nearest(a, &known, |p| works.contains(&p.id))?
                }
                _ => return None,
            };
            let from = at(g, a.asker)?.tile;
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
    let which = || Some(lingua::english::lead::Response::WhichPlace.plan(a.reg));
    match site::named(a, name) {
        Named::None if distance => None,
        Named::None => person(a, name),
        Named::Several(_) => which(),
        Named::One(_) if met => which(),
        Named::One(id) => {
            let p = world.places.get(id.index())?;
            let s = Say::new(Act::Assert, Concept::Be).agent(Np::Name(p.name.clone()));
            match at(a.g, a.asker).map(|st| dist(st.tile, p.entry)) {
                Some(t) if t <= NEAR => sure(a, s.quality(Quality::Near)),
                Some(t) if t <= WALK => sure(a, s.thing(Np::Name("a short walk".to_string()))),
                Some(_) => sure(a, s.quality(Quality::Far)),
                None => sure(a, s.place(the(Concept::Town))),
            }
        }
    }
}

/// Where the people of a trade whom `me` knows work, nearest to the one asked; or that `me` knows none.
pub(super) fn trade_where(a: &Ask, concept: Concept, trades: &[&str]) -> SpeechPlan {
    let world = a.g.sim.world();
    let works = known_trade_works(a, trades);
    let known = if has_wide_claims(a) { Some(known_places(a)) } else { None };
    let from = at(a.g, a.me).map(|s| s.tile);
    let best = world
        .places
        .iter()
        .filter(|p| works.contains(&p.id) && known.as_ref().is_none_or(|k| k.contains(&p.id)))
        .min_by_key(|p| (from.map_or(0, |t| dist(t, p.entry)), p.id));
    match best {
        Some(p) => where_content(the(concept), p).certainty(Certainty::Sure).register(a.reg).said(),
        None => Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).thing(Np::A(concept)).no().register(a.reg).said(),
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
    Some(told(a, t, ladder).unwrap_or_else(|| Say::bare(Act::Assert).certainty(Certainty::DontKnow).register(a.reg).said()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::Projects;
    use crate::speech::resident_stands;
    use kernel::Unit;
    use lingua::english::{Engine, LanguageContext, LanguageEngine};
    use overmind::{Persona, Society};
    use sim::Sim;
    use world::things::Stand;
    use know::fx::{Belief, GistForms};
    use world::{Evidence, Gist, Params, Pos, Who, Sheet, Skill, Temperament};

    struct Town {
        sim: Sim,
        soc: Society,
        projects: Projects,
        stands: Vec<Stand>,
        visitor: PersonId,
    }

    fn town() -> Town {
        let world = genesis::generate(&Params { seed: 1, ..Params::default() });
        let visitor = PersonId(world.people.len() as u32);
        let sim = Sim::new(world);
        let h = Unit::HALF;
        let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
        let soc = Society::from_world(sim.world(), persona, sim.now());
        let mut stands = resident_stands(&sim);
        stands.push(Stand { who: visitor, place: None, tile: Pos::new(0, 0) });
        Town { sim, soc, projects: Projects::new(), stands, visitor }
    }

    fn route_for(t: &Town, me: PersonId, asker: PersonId, destination: Concept, from_home: bool) -> Option<Route> {
        let g = Ground { sim: &t.sim, soc: &t.soc, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
        let a = Ask { me, asker, now: GameTime(0), reg: Register::Plain, g: &g };
        route(&a, destination, from_home)
    }

    impl Town {
        fn place(&self, kind: PlaceKind) -> &Place {
            self.sim.world().places.iter().find(|p| p.kind == kind).expect("a place of the kind")
        }

        /// What `me` says to a line, on day `day`: the realised text, or "(not a question of the place)".
        fn ask(&self, me: PersonId, line: &str, day: u32) -> String {
            let g = Ground { sim: &self.sim, soc: &self.soc, living: None, projects: &self.projects, stands: self.stands.clone(), quote: None, requests: &[] };
            let analysis = Engine.analyze(line, &LanguageContext::everything());
            let r = analysis.readings.first().unwrap_or_else(|| panic!("no reading of {line:?}"));
            let a = Ask { me, asker: me, now: GameTime(u64::from(day) * 86_400 + 40_000), reg: Register::Plain, g: &g };
            match r.utt.content.as_ref().and_then(|c| reply(&a, r.utt.act, c)) {
                Some(plan) => Engine.realize(&plan, &LanguageContext::everything()).text,
                None => "(not a question of the place)".to_string(),
            }
        }

        fn hold(&mut self, who: PersonId, about: PersonId, at: PlaceId, day: u32, confidence: u8) {
            let claim = Gist::new("Live").agent(Who::Person(about)).at(Site::At(at)).on(Moment::Day(day));
            let b = Belief {
                claim,
                confidence: Unit::from_percent(confidence),
                evidence: Evidence::Witnessed,
                teller: None,
                via: None,
                hops: 0,
                acquired: GameTime(u64::from(day) * 86_400),
                worn: 0,
            };
            self.soc.minds.learn(who, b);
        }

        /// A resident whose first name the reader takes, who is not `not` and whom none of them knows: the person and the name.
        fn named(&self, not: &[PersonId]) -> (PersonId, String) {
            for p in &self.sim.world().people {
                let first = p.name.split_whitespace().next().unwrap_or("").to_string();
                let a = Engine.analyze(&format!("Where is {first}?"), &LanguageContext::everything());
                let clean = a.unknown.is_empty() && a.readings.first().and_then(|r| r.utt.content.as_ref()).is_some_and(|c| c.agent == Arg::Name(first.clone()));
                let unique = self.sim.world().people.iter().filter(|q| q.name.split_whitespace().next() == Some(first.as_str())).count() == 1;
                let strange = not.iter().all(|&m| self.soc.minds.relation(m, p.id).familiarity == 0);
                if !not.contains(&p.id) && clean && unique && strange {
                    return (p.id, first);
                }
            }
            panic!("no resident with a name the reader takes");
        }
    }

    const DONT: &str = "I don't know.";

    #[test]
    fn where_is_a_place_known_and_unknown() {
        let t = town();
        let me = PersonId(0);
        let inn = t.place(PlaceKind::Tavern).name.clone();
        let shop = t.place(PlaceKind::Store).name.clone();
        assert_eq!(t.ask(me, "Where is the inn?", 1), format!("The inn is {inn}."));
        assert_eq!(t.ask(me, "Where is the shop?", 1), format!("The shop is {shop}."));
        // A stranger to the town, out of doors, knows no place.
        assert_eq!(t.ask(t.visitor, "Where is the inn?", 1), DONT);
        assert_eq!(t.ask(t.visitor, "Where is the shop?", 1), DONT);
    }

    #[test]
    fn which_way_is_a_place_is_where_it_is() {
        let t = town();
        let me = PersonId(0);
        let well = t.place(PlaceKind::Well).name.clone();
        assert_eq!(t.ask(me, "Which way is the well?", 1), t.ask(me, "Where is the well?", 1));
        assert!(t.ask(me, "Which way is the well?", 1).contains(&well));
        // no direction or distance is told: the legend has neither
        assert_eq!(t.ask(t.visitor, "Which way is the well?", 1), DONT);
    }

    #[test]
    fn where_is_a_trade_known_and_unknown() {
        let mut t = town();
        let world = t.sim.world();
        let smith = world.people.iter().find(|p| p.trade == "smith").expect("a smith");
        let shop = world.place(smith.work).name.clone();
        let me = world.people.iter().find(|p| p.id != smith.id && p.home != smith.work && p.work != smith.work && p.home != smith.home).expect("another").id;
        let smith = smith.id;
        assert_eq!(t.ask(me, "Where can I find the smith?", 1), DONT);
        t.soc.minds.adjust(me, smith, 20, 0, 0);
        assert_eq!(t.ask(me, "Where can I find the smith?", 1), format!("The smith is at {shop}."));
    }

    #[test]
    fn a_kind_is_answered_by_its_name() {
        let mut t = town();
        let inn = t.place(PlaceKind::Tavern).name.clone();
        assert_eq!(t.ask(PersonId(0), "Where is the inn?", 1), format!("The inn is {inn}."));
        // A person or a thing located at a place is "at" it.
        let smith = t.sim.world().people.iter().find(|p| p.trade == "smith").expect("a smith");
        let (work, smith) = (t.sim.world().place(smith.work).name.clone(), smith.id);
        t.soc.minds.adjust(PersonId(0), smith, 20, 0, 0);
        assert_eq!(t.ask(PersonId(0), "Where can I find the smith?", 1), format!("The smith is at {work}."));
    }

    #[test]
    fn sleep_answer_keeps_can() {
        let t = town();
        let inn = t.place(PlaceKind::Tavern).name.clone();
        assert_eq!(t.ask(PersonId(0), "Where can I sleep?", 1), format!("You can sleep at {inn}."));
        assert_eq!(t.ask(PersonId(0), "Where could I sleep tonight?", 1), format!("You can sleep at {inn}."));
        assert_eq!(t.ask(PersonId(0), "Where can I eat?", 1), format!("You can eat at {inn}."));
    }

    #[test]
    fn where_to_sleep_and_eat_known_and_unknown() {
        let mut t = town();
        let inn = t.place(PlaceKind::Tavern).clone();
        let me = PersonId(0);
        assert_eq!(t.ask(me, "Where can I sleep?", 1), format!("You can sleep at {}.", inn.name));
        assert_eq!(t.ask(me, "Where can I eat?", 1), format!("You can eat at {}.", inn.name));
        assert_eq!(t.ask(t.visitor, "Where can I sleep?", 1), DONT);
        assert_eq!(t.ask(t.visitor, "Where can I eat?", 1), DONT);
        // A stranger who was told where someone was knows that place, and no other.
        t.hold(t.visitor, me, inn.id, 1, 90);
        assert_eq!(t.ask(t.visitor, "Where can I sleep?", 1), format!("You can sleep at {}.", inn.name));
        assert_eq!(t.ask(t.visitor, "Where can I eat?", 1), format!("You can eat at {}.", inn.name));
    }

    #[test]
    fn where_am_i_and_what_is_this_place_called() {
        let mut t = town();
        let me = PersonId(0);
        let here = t.sim.world().place(t.stands[0].place.expect("at home at the start")).name.clone();
        assert_eq!(t.ask(me, "Where am I?", 1), format!("You are at {here}."));
        let a = Engine.analyze("What is this place called?", &LanguageContext::everything());
        let c = a.readings[0].utt.content.clone().expect("a clause");
        let said = |t: &Town, who| {
            let g = Ground { sim: &t.sim, soc: &t.soc, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
            let ask = Ask { me: who, asker: who, now: GameTime(0), reg: Register::Plain, g: &g };
            reply(&ask, a.readings[0].utt.act, &c).map(|p| Engine.realize(&p, &LanguageContext::everything()).text)
        };
        assert_eq!(said(&t, me), Some(format!("The place is {here}.")));
        assert_eq!(said(&t, t.visitor), Some(DONT.to_string()));
        assert_eq!(t.ask(t.visitor, "Where am I?", 1), DONT);
        // Standing in a place, a stranger can read its name.
        let inn = t.place(PlaceKind::Tavern).id;
        let v = t.visitor;
        t.stands.last_mut().expect("the visitor").place = Some(inn);
        assert_eq!(t.ask(v, "Where am I?", 1), format!("You are at {}.", t.sim.world().place(inn).name));
    }

    #[test]
    fn where_is_a_person_known_and_unknown() {
        let mut t = town();
        let me = PersonId(0);
        let (mara, name) = t.named(&[me]);
        let inn = t.place(PlaceKind::Tavern).clone();
        let line = format!("Where is {name}?");
        let full = t.sim.world().people[mara.index()].name.clone();
        // Not met: nothing is known, whatever the world holds.
        assert_eq!(t.ask(me, &line, 5), DONT);
        // Met, but nothing held: still nothing.
        t.soc.minds.adjust(me, mara, 30, 0, 0);
        assert_eq!(t.ask(me, &line, 5), DONT);
        // Seen today: said as it is. Seen days ago: "I think", with the day.
        t.hold(me, mara, inn.id, 5, 90);
        assert_eq!(t.ask(me, &line, 5), format!("{full} is at {} today.", inn.name));
        assert_eq!(t.ask(me, &line, 6), format!("I think {full} was at {} yesterday.", inn.name));
        assert!(t.ask(me, &line, 9).starts_with(&format!("I think {full} ")), "{}", t.ask(me, &line, 9));
    }

    #[test]
    fn answers_come_from_knowledge_not_the_world() {
        let mut t = town();
        let me = PersonId(0);
        let (other, name) = t.named(&[me]);
        let line = format!("Where is {name}?");
        // The world: where `other` stands, and the inn. None of it is told to one who does not know it.
        let truth = t.stands[other.index()].place;
        assert_eq!(t.ask(t.visitor, "Where is the inn?", 1), DONT);
        assert_eq!(t.ask(me, &line, 1), DONT);
        // What `me` holds is told, even when the world has moved on.
        t.soc.minds.adjust(me, other, 30, 0, 0);
        let elsewhere = t.sim.world().places.iter().find(|p| Some(p.id) != truth && p.kind == PlaceKind::Well).expect("a well").clone();
        t.hold(me, other, elsewhere.id, 1, 90);
        let full = t.sim.world().people[other.index()].name.clone();
        assert_eq!(t.ask(me, &line, 1), format!("{full} is at {} today.", elsewhere.name));
        // And a question that is not about a place is not taken.
        assert_eq!(t.ask(me, "Where do you work?", 1), "(not a question of the place)");
    }

    /// What `me` says to `asker`, who stands at `tile`, to a line (the reader's reading, the answer of this file).
    fn ask_from(t: &mut Town, asker: PersonId, tile: Option<Pos>, me: PersonId, line: &str) -> String {
        t.stands.retain(|s| s.who != asker);
        if let Some(tile) = tile {
            t.stands.push(Stand { who: asker, place: None, tile });
        }
        let g = Ground { sim: &t.sim, soc: &t.soc, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
        let analysis = Engine.analyze(line, &LanguageContext::everything());
        let r = analysis.readings.first().unwrap_or_else(|| panic!("no reading of {line:?}"));
        let a = Ask { me, asker, now: GameTime(40_000), reg: Register::Plain, g: &g };
        match r.utt.content.as_ref().and_then(|c| reply(&a, r.utt.act, c)) {
            Some(plan) => Engine.realize(&plan, &LanguageContext::everything()).text,
            None => "(not a question of the place)".to_string(),
        }
    }

    #[test]
    fn how_far_is_told_from_the_map_in_three_steps() {
        let mut t = town();
        let door = t.place(PlaceKind::Tavern).entry;
        let (me, v) = (PersonId(0), t.visitor);
        let at = |dx: i32| Some(Pos::new(door.x + dx, door.y));
        for (dx, said) in [(0, "It is near."), (NEAR, "It is near."), (NEAR + 1, "It is a short walk."), (WALK, "It is a short walk."), (WALK + 1, "It is far.")] {
            assert_eq!(ask_from(&mut t, v, at(dx), me, "How far is the inn?"), said, "{dx} tiles");
            assert_eq!(ask_from(&mut t, v, at(dx), me, "Is the inn far?"), said, "{dx} tiles");
        }
        // unknown: an asker who stands nowhere, "it", a place the one asked does not know
        assert_eq!(ask_from(&mut t, v, None, me, "How far is the inn?"), DONT);
        assert_eq!(ask_from(&mut t, v, at(3), me, "Is it far?"), DONT);
        assert_eq!(ask_from(&mut t, v, at(3), v, "How far is the inn?"), DONT);
    }

    /// 5L3c: "called" is the name of a place; "nearby" is a place within the near distance of the asker.
    #[test]
    fn a_place_called_and_a_place_nearby() {
        let mut t = town();
        let door = t.place(PlaceKind::Tavern).entry;
        let (inn, shop) = (t.place(PlaceKind::Tavern).name.clone(), t.place(PlaceKind::Store).name.clone());
        let (me, v) = (PersonId(0), t.visitor);
        let here = t.sim.world().place(t.stands[0].place.expect("at home at the start")).name.clone();
        assert_eq!(t.ask(me, "What is this place called?", 1), format!("The place is {here}."));
        assert_eq!(t.ask(t.visitor, "What is this place called?", 1), DONT);
        assert_eq!(t.ask(me, "What is the inn called?", 1), format!("The inn is {inn}."));
        assert_eq!(t.ask(me, "What is the shop called?", 1), format!("The shop is {shop}."));
        let town_name = t.sim.world().name.clone();
        assert_eq!(t.ask(me, "What is this town called?", 1), format!("The town is {town_name}."));
        assert_eq!(t.ask(v, "What is this town called?", 1), DONT);
        // nearby: the place of the kind is within NEAR tiles of the asker, or it is a walk, or far
        let at = |dx: i32| Some(Pos::new(door.x + dx, door.y));
        for (dx, said) in [(0, "The inn is near."), (NEAR, "The inn is near."), (NEAR + 1, "The inn is a short walk."), (WALK + 1, "The inn is far.")] {
            assert_eq!(ask_from(&mut t, v, at(dx), me, "Is there an inn nearby?"), said, "{dx} tiles");
        }
        assert_eq!(ask_from(&mut t, v, None, me, "Is there an inn nearby?"), DONT);
    }

    #[test]
    fn route_uses_only_places_the_resident_knows() {
        let t = town();
        assert!(route_for(&t, t.visitor, t.visitor, Concept::Shop, false).is_none());
    }

    #[test]
    fn route_reports_the_bearing_to_the_place_door() {
        let mut t = town();
        let shop = t.place(PlaceKind::Store).clone();
        let origin = Pos::new(shop.entry.x + 5, shop.entry.y - 3);
        let v = t.visitor;
        let stand = t.stands.iter_mut().find(|s| s.who == v).expect("the visitor");
        stand.place = None;
        stand.tile = origin;

        let route = route_for(&t, PersonId(0), v, Concept::Shop, false).expect("known shop");
        let target = t.sim.world().places.iter().find(|p| p.name == route.name).expect("route's place");
        assert_eq!(route.dx, target.entry.x - origin.x);
        assert_eq!(route.dy, target.entry.y - origin.y);
        assert_ne!((route.dx, route.dy), (0, 0));

        let stand = t.stands.iter_mut().find(|s| s.who == v).expect("the visitor");
        stand.place = Some(target.id);
        stand.tile = target.entry;
        let here = route_for(&t, PersonId(0), v, Concept::Shop, false).expect("shop where the asker stands");
        assert!(here.here);
        assert_eq!((here.dx, here.dy), (0, 0));
    }

    #[test]
    fn route_from_home_uses_the_residents_home_door() {
        let mut t = town();
        let me = PersonId(0);
        let home = t.sim.world().people[me.index()].home;
        let home_entry = t.sim.world().place(home).entry;
        let asker = t.visitor;
        let shop = t.place(PlaceKind::Store).clone();
        let stand = t.stands.iter_mut().find(|s| s.who == asker).expect("the visitor");
        stand.place = Some(shop.id);
        stand.tile = shop.entry;

        let route = route_for(&t, me, asker, Concept::Shop, true).expect("known shop from home");
        let target = t.sim.world().places.iter().find(|p| p.name == route.name).expect("route's place");
        assert_eq!(route.dx, target.entry.x - home_entry.x);
        assert_eq!(route.dy, target.entry.y - home_entry.y);
        assert!(!route.here, "the speaker's home is not the shop");
        assert_ne!((route.dx, route.dy), (0, 0));
    }

    #[test]
    fn a_forge_route_leads_to_a_known_smith_not_the_nearest_joinery() {
        let mut t = town();
        let world = t.sim.world();
        let smith = world.people.iter().find(|p| p.trade == "smith").expect("a smith");
        let carpenter = world.people.iter().find(|p| p.trade == "carpenter").expect("a carpenter");
        assert_ne!(smith.work, carpenter.work, "the fixture has distinct forge and joinery places");
        let (me, asker, carpenter_work, smith_work) = (carpenter.id, t.visitor, carpenter.work, smith.work);
        let carpenter_door = world.place(carpenter_work).entry;
        let smith_name = world.place(smith_work).name.clone();
        let carpenter_name = world.place(carpenter_work).name.clone();
        assert!(smith_name.ends_with("Forge"));
        assert!(carpenter_name.ends_with("Joinery"));
        t.soc.minds.adjust(me, smith.id, 20, 0, 0);
        let stand = t.stands.iter_mut().find(|s| s.who == asker).expect("the visitor");
        stand.place = Some(carpenter_work);
        stand.tile = carpenter_door;

        let route = route_for(&t, me, asker, Concept::Forge, false).expect("known smith's forge");
        assert_eq!(route.name, smith_name);
        assert_ne!(route.name, carpenter_name);
    }

    #[test]
    fn mill_does_not_resolve_to_an_unrelated_workshop() {
        let t = town();
        assert!(route_for(&t, PersonId(0), t.visitor, Concept::Mill, false).is_none());
    }
}
