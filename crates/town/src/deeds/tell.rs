//! The claims of deeds, and how the town comes to hold one.

use kernel::{EventId, PersonId, PlaceId, Unit};
use know::claim::Claim;
use know::{Held, Onlooker};
use lingua::mcl::edit::{self, Val};
use lingua::mcl::{legend, Ent, Message, Node, Role};
use world::things::Stand;
use world::{Attribute, Deed, Evidence, Gist, Moment, Pos, Site, Stuff, Who};

use crate::concepts::mcl_of_thing;
use crate::report::{Cause, What};
use crate::sight::{gap, Sight};
use crate::{Ctx, Life};

/// A deed done at a tile: what is true of it, and the line the chronicle keeps.
pub(super) struct Deeded {
    pub claim: Claim,
    pub at: Pos,
    pub place: PlaceId,
    pub event: Option<EventId>,
    pub text: String,
}

/// Who holds a deed: its doer as its own, the one it was done to whole, and those who may have seen.
pub(super) struct Parties {
    pub doer: Option<PersonId>,
    pub wronged: Option<PersonId>,
    pub onlookers: Vec<PersonId>,
    /// Where the goods of a theft lay, as somebody standing there.
    pub goods: Option<Stand>,
}

fn of_kind(name: &str) -> Option<Val> {
    let concept = legend::concept(name)?;
    Some(thing(concept))
}

fn thing(concept: lingua::mcl::Concept) -> Val {
    Val::Node(Node::En(Ent::Desc { concept, count: None, qualities: Vec::new(), of: None, given: false }))
}

fn wide(m: &Message) -> Option<Claim> {
    Claim::try_from_message_wide(m).ok()
}

/// An event of the legend with its roles; none when the legend has no such event.
fn event(name: &str, roles: &[(Role, Val)]) -> Option<Claim> {
    legend::concept(name)?;
    let m = roles.iter().fold(edit::event(name), |m, (role, value)| edit::with_role(&m, *role, value));
    wide(&m)
}

pub(super) fn theft(by: Who, owner: PersonId, kind: world::things::Kind, place: PlaceId, day: u32) -> Option<Claim> {
    let gist = Gist::new("Steal").agent(by).patient(Who::Person(owner)).at(Site::At(place)).on(Moment::Day(day));
    wide(&edit::with_role(Claim::from_gist(&gist).message(), Role::Theme, &thing(mcl_of_thing(kind))))
}

pub(super) fn lost(owner: PersonId, place: PlaceId, day: u32) -> Option<Claim> {
    event("Lose", &[(Role::Agent, edit::person(owner.0)), (Role::Theme, of_kind("Thing")?), (Role::Place, edit::place(place.0)), (Role::Time, edit::day(day))])
}

pub(super) fn insult(by: PersonId, to: PersonId, place: PlaceId, day: u32) -> Claim {
    Claim::from_gist(&Gist::new("Insult").agent(Who::Person(by)).patient(Who::Person(to)).at(Site::At(place)).on(Moment::Day(day)))
}

pub(super) fn fright(by: Who, to: PersonId, site: Site, day: u32) -> Claim {
    Claim::from_gist(&Gist::new("Frighten").agent(by).patient(Who::Person(to)).at(site).on(Moment::Day(day)))
}

/// A fall or a burn.
pub(super) fn mishap(name: &str, who: PersonId, place: PlaceId, day: u32) -> Option<Claim> {
    event(name, &[(Role::Agent, edit::person(who.0)), (Role::Place, edit::place(place.0)), (Role::Time, edit::day(day))])
}

pub(super) fn aid(by: PersonId, to: PersonId, day: u32) -> Claim {
    Claim::from_gist(&Gist::new("Aid").agent(Who::Person(by)).patient(Who::Person(to)).on(Moment::Day(day)))
}

pub(super) fn gift(by: PersonId, to: PersonId, kind: world::things::Kind, day: u32) -> Option<Claim> {
    let gist = Gist::new("Give").agent(Who::Person(by)).patient(Who::Person(to)).on(Moment::Day(day));
    wide(&edit::with_role(Claim::from_gist(&gist).message(), Role::Theme, &thing(mcl_of_thing(kind))))
}

pub(super) fn paid(by: PersonId, to: PersonId, coins: u32, day: u32) -> Option<Claim> {
    let gist = Gist::new("Give").agent(Who::Person(by)).patient(Who::Person(to)).thing(Stuff::Coins(u16::try_from(coins).ok()?)).on(Moment::Day(day));
    Some(Claim::from_gist(&gist))
}

/// A tool that broke; none until the legend names the event.
pub(super) fn broke(owner: PersonId, kind: world::things::Kind, day: u32) -> Option<Claim> {
    event("Break", &[(Role::Agent, edit::person(owner.0)), (Role::Theme, thing(mcl_of_thing(kind))), (Role::Time, edit::day(day))])
}

pub(super) fn ill(who: PersonId) -> Option<Claim> {
    event("Be", &[(Role::Theme, edit::person(who.0)), (Role::Quality, of_kind("Ill")?)])
}

impl Life {
    /// `who` holds `claim` as something of their own life.
    pub(super) fn own_belief(&mut self, who: PersonId, claim: &Claim, cx: &mut Ctx) {
        let held = Held { claim: claim.clone(), confidence: Unit::ONE, evidence: Evidence::Own, teller: None, via: None, hops: 0, acquired: cx.sim.now(), worn: 0 };
        cx.soc.minds.learn_held(who, held);
    }

    /// The household of `of` hears it from them.
    pub(super) fn household_hears(&mut self, of: PersonId, claim: &Claim, cx: &mut Ctx) {
        let home = cx.sim.world().person(of).home;
        let others: Vec<PersonId> = cx.sim.world().people.iter().filter(|p| p.home == home && p.id != of && p.id.index() < self.folk).map(|p| p.id).collect();
        for who in others {
            self.told_by(of, who, claim, cx);
        }
    }

    pub(super) fn told_by(&mut self, teller: PersonId, who: PersonId, claim: &Claim, cx: &mut Ctx) {
        let held = Held { claim: claim.clone(), confidence: Unit::from_percent(90), evidence: Evidence::Told, teller: Some(teller), via: None, hops: 1, acquired: cx.sim.now(), worn: 0 };
        cx.soc.minds.learn_held(who, held);
    }

    /// The deed is noted, its parties hold it, those who can see it see it, and those it is news to
    /// weigh it. Returns who newly or already saw it.
    pub(super) fn tell_deed(&mut self, deed: &Deeded, who: Parties, cx: &mut Ctx) -> Vec<PersonId> {
        let now = cx.sim.now();
        let actor = who.doer.or(who.wronged);
        let mut record = Deed::new(deed.claim.message().clone(), deed.at);
        record.event = deed.event;
        // In a building an onlooker is as far off as what they watch, the doer or the goods; out of doors, as the spot.
        let stands = self.chat_stands(cx.sim);
        let sight = Sight::in_town(cx.sim, &stands);
        let watched: Vec<Stand> = who.doer.map(|d| stands[d.index()]).into_iter().chain(who.goods).collect();
        let onlookers: Vec<Onlooker> = who
            .onlookers
            .iter()
            .map(|&p| {
                let b = &cx.sim.bodies()[p.index()];
                let me = &stands[p.index()];
                let near = watched.iter().filter(|w| b.inside() == Some(deed.place) && sight.sees(me, w)).map(|w| gap(me, w)).min();
                let steps = if let Some(tiles) = near { tiles as u32 } else { world::built::tile_of(b.x, b.y).steps_to(deed.at) };
                Onlooker { who: p, steps, senses: cx.soc.people[p.index()].sheet.attribute(Attribute::Senses), busy: b.moving }
            })
            .collect();
        let seen = if onlookers.is_empty() {
            None
        } else {
            let dark = !(6..21).contains(&now.hour());
            let w = cx.soc.minds.witness_held(&record, &onlookers, dark, self.seed, now);
            self.chat.remember_witnesses(&record, &w, now, cx.sim.world());
            Some(w)
        };
        if let Some(who) = actor {
            let cause = Cause::event(deed.event);
            self.note(Some(deed.place), What::Deed { who, claim: Some(deed.claim.clone()), text: deed.text.clone() }, [cause, Cause::None]);
        }
        for p in [who.doer, who.wronged].into_iter().flatten() {
            self.own_belief(p, &deed.claim, cx);
        }
        if let Some(p) = who.wronged {
            self.weigh(p, &deed.claim, cx);
        }
        let Some(w) = seen else { return Vec::new() };
        for (k, p) in w.seen.iter().enumerate() {
            if w.newly.contains(p) {
                let took = cx.soc.minds.held(*p, &w.took[k]).map_or_else(|| w.took[k].clone(), |b| b.claim.clone());
                self.weigh(*p, &took, cx);
            }
        }
        w.seen
    }
}
