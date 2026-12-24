//! What a resident perceives of stock, and who stands within hearing (A11).

use super::*;

/// A resident at its own workplace sees what lies there; that is how it comes to believe it. A matter of the place:
/// whoever works there knows what its store room and its cellar hold.
pub(super) fn perceive(who: PersonId, work: PlaceId, world: &world::World, living: &Living, minds: &mut know::Minds, now: GameTime, stock: Option<&Stock>) {
    let kinds = [Stuff::Flour, Stuff::Grain, Stuff::Wood];
    for k in kinds {
        // What lies at the place and what the resident carries is at hand alike.
        let n = match stock {
            Some(s) => s.of(k, Holder::Place(work)) + s.of(k, Holder::Person(who)),
            None => admit::world_stock(world, &living.things, k, Holder::Place(work)) + admit::world_stock(world, &living.things, k, Holder::Person(who)),
        };
        let key = place_key(k, work);
        minds.observe_state(who, key, n, now, now, Stability::Mutable);
        minds.resolve_reports(who, key, now);
    }
}

/// How many of the three perceived kinds each holder has, counted in one pass over the things,
/// so that a minute's look does not count the whole world once for every resident. Equal to
/// `admit::world_stock` for those kinds while the things do not change.
pub(crate) struct Stock {
    pub(super) held: BTreeMap<u32, [u32; 3]>,
    pub(super) place: BTreeMap<u32, [u32; 3]>,
}

impl Stock {
    pub(super) const KINDS: [Stuff; 3] = [Stuff::Flour, Stuff::Grain, Stuff::Wood];

    pub(super) fn count(world: &world::World, things: &world::things::Things) -> Stock {
        let mut s = Stock { held: BTreeMap::new(), place: BTreeMap::new() };
        for id in things.ids() {
            let Some(t) = things.get(id) else { continue };
            let Some(k) = Self::KINDS.iter().position(|&k| k == t.kind) else { continue };
            let (map, key) = match things.root(id) {
                world::things::At::Held(p) => (&mut s.held, p.0),
                at => match crate::handle::place_at(world, at) {
                    Some(place) => (&mut s.place, place.0),
                    None => continue,
                },
            };
            map.entry(key).or_insert([0; 3])[k] += u32::from(t.qty);
        }
        s
    }

    pub(super) fn of(&self, kind: Stuff, holder: Holder) -> i32 {
        let Some(k) = Self::KINDS.iter().position(|&x| x == kind) else { return 0 };
        let n = match holder {
            Holder::Person(p) => self.held.get(&p.0),
            Holder::Place(p) => self.place.get(&p.0),
        };
        i32::try_from(n.map_or(0, |a| a[k])).unwrap_or(i32::MAX)
    }
}

/// The stands ordered by place, level and column, so that who stands within hearing of one is found by
/// a range of columns, not by looking at everybody.
pub(crate) struct Grid {
    pub(super) v: Vec<(u64, i32, usize)>,
}

impl Grid {
    pub(super) fn key(s: &Stand) -> u64 {
        s.place.map_or(0, |p| (u64::from(p.0) + 1) << 8 | u64::from(s.level as u8))
    }

    pub(super) fn build(stands: &[Stand]) -> Grid {
        let mut v: Vec<(u64, i32, usize)> = stands.iter().enumerate().map(|(i, s)| (Self::key(s), s.tile().x, i)).collect();
        v.sort_unstable();
        Grid { v }
    }

    /// The indexes of the stands on the same level of the same place within `NEAR` columns of `me`.
    pub(super) fn column(&self, me: &Stand) -> impl Iterator<Item = usize> + '_ {
        let (k, mx) = (Self::key(me), me.tile().x);
        let lo = self.v.partition_point(|&(p, x, _)| (p, x) < (k, mx - NEAR));
        self.v[lo..].iter().take_while(move |&&(p, x, _)| p == k && x <= mx + NEAR).map(|&(_, _, i)| i)
    }
}

/// The believed shortages at a workplace: (thing, how many are lacking, evidence). Flour counts
/// the grain that could be milled (two grain to a flour). Unknown stock is no shortage: a resident
/// that has not seen its shelves has nothing to say about them.
pub(crate) fn shortages(who: PersonId, work: PlaceId, living: &Living, minds: &know::Minds, now: GameTime) -> Vec<(Stuff, u32, StateKey)> {
    let mut out = Vec::new();
    for (kind, need) in planned_need(living) {
        let key = place_key(kind, work);
        let Some(own) = believed(minds, who, key, now) else { continue };
        let have = if kind == Stuff::Flour {
            own.max(0) as u32 + believed(minds, who, place_key(Stuff::Grain, work), now).unwrap_or(0).max(0) as u32 / 2
        } else {
            own.max(0) as u32
        };
        if have < need {
            out.push((kind, need - have, key));
        }
    }
    out
}

/// The kind a spoken concept means to a resident who is short of it, with how many it lacks: the
/// first of the kinds the word may mean that the resident believes its workplace lacks.
pub(crate) fn needed_kind(me: PersonId, concept: Concept, g: &Ground, now: GameTime) -> Option<(Stuff, u32)> {
    let l = g.living?;
    let work = g.sim.world().people.get(me.index())?.work;
    let short = shortages(me, work, l, &g.soc.minds, now);
    kinds_for(concept).iter().find_map(|&k| short.iter().find(|s| s.0 == k).map(|s| (k, s.1)))
}

/// The food a resident who carries none and stands in an inn that is not its own takes a price for
/// (packet M7): a customer is short of bread though its workplace is not short of anything.
pub(crate) fn hungry_for(me: PersonId, concept: Concept, g: &Ground) -> Option<Stuff> {
    if !matches!(concept, Concept::Bread | Concept::Food) {
        return None;
    }
    let l = g.living?;
    let world = g.sim.world();
    let here = g.stands.iter().find(|s| s.who == me)?.place?;
    if world.place(here).kind != PlaceKind::Tavern || world.people.get(me.index())?.work == here {
        return None;
    }
    let food = admit::world_stock(world, &l.things, Stuff::Loaf, Holder::Person(me)) + admit::world_stock(world, &l.things, Stuff::Stew, Holder::Person(me));
    (food == 0).then_some(Stuff::Loaf)
}
/// The resident believes `o` knows what it holds of `kind` (from seeing or hearing it say so), and
/// has no reason to doubt what `o` reports of stock: the trust is not below four in ten.
pub(crate) fn knows_and_trusted(minds: &know::Minds, who: PersonId, o: PersonId, kind: Stuff) -> bool {
    minds.believes_knows(who, o, person_key(kind, o)).is_some() && minds.trust(who, o, TrustDomain::StockReport).estimate().0 >= Fx::from_ratio(2, 5)
}

/// Whether a said line from `a` carries to `b`: they are together (`Sight::sees`) and no more than `NEAR` tiles apart.
pub(super) fn within(sight: &Sight, a: &Stand, b: &Stand) -> bool {
    sight.together(a, b, NEAR)
}
