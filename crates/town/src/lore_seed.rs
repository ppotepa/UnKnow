//! Organic resident knowledge seeding into `know::Minds` (stage 9, 9S1b/9S2).
use crate::concepts;
use kernel::{GameTime, PersonId, PlaceId, Unit};
use know::claim::Claim;
use know::{Held, Minds};
use lingua::mcl::dict::{self, Rel};
use lingua::mcl::{self, legend, Act, Attrs, Certainty, Ent, Message, Node, NodeId, Role, Source};
use world::{Evidence, World};

fn desc(concept: mcl::Concept) -> Ent {
    Ent::Desc { concept, count: None, qualities: Vec::new(), of: None, given: false }
}

fn claim_of(ev_name: &str, roles_ents: &[(Role, Ent)]) -> Option<Claim> {
    let ev = legend::concept(ev_name)?;
    let mut nodes = Vec::with_capacity(1 + roles_ents.len());
    nodes.push(Node::Nx { start: 0, len: 0 });
    let mut roles = Vec::with_capacity(roles_ents.len());
    for (r, ent) in roles_ents {
        let id = NodeId(u8::try_from(nodes.len()).ok()?);
        nodes.push(Node::En(ent.clone()));
        roles.push((*r, id));
    }
    nodes[0] = Node::Ev { concept: ev, roles, attrs: Attrs::NONE };
    let msg = Message {
        act: Act::Assert,
        speaker: Ent::Speaker,
        addressee: Ent::Addressee,
        certainty: Certainty::Sure,
        source: Source::None,
        nodes,
        names: Vec::new(),
    }
    .canonical();
    Claim::try_from_message_wide(&msg).ok()
}

fn be_claim(who: PersonId, trade: mcl::Concept, work: PlaceId) -> Option<Claim> {
    claim_of(
        "Be",
        &[
            (Role::Theme, Ent::Person(who.0)),
            (Role::Quality, desc(trade)),
            (Role::Place, Ent::Place(work.0)),
        ],
    )
}

fn labour_claim(who: PersonId, work: PlaceId) -> Option<Claim> {
    claim_of("Labour", &[(Role::Agent, Ent::Person(who.0)), (Role::Place, Ent::Place(work.0))])
}

fn sell_claim(who: PersonId, good: mcl::Concept, work: PlaceId) -> Option<Claim> {
    claim_of(
        "Sell",
        &[
            (Role::Agent, Ent::Person(who.0)),
            (Role::Theme, desc(good)),
            (Role::Place, Ent::Place(work.0)),
        ],
    )
}

fn live_claim(who: PersonId, home: PlaceId) -> Option<Claim> {
    claim_of("Live", &[(Role::Agent, Ent::Person(who.0)), (Role::Place, Ent::Place(home.0))])
}

fn already_seeded(minds: &Minds, me: PersonId) -> bool {
    minds.held_of(me).iter().any(|h| {
        if !h.claim.is_wide() {
            return false;
        }
        let m = h.claim.message();
        let Some(Node::Ev { concept, roles, .. }) = m.nodes.first() else {
            return false;
        };
        if !matches!(legend::name_of(*concept), "Be" | "Labour") {
            return false;
        }
        roles.iter().any(|(r, id)| {
            matches!(r, Role::Theme | Role::Agent)
                && matches!(m.nodes.get(usize::from(id.0)), Some(Node::En(Ent::Person(pid))) if *pid == me.0)
        })
    })
}

fn learn(minds: &mut Minds, holder: PersonId, claim: Option<Claim>, conf: Unit, evidence: Evidence, hops: u8, now: GameTime) {
    let Some(claim) = claim else { return };
    minds.learn_held(
        holder,
        Held { claim, confidence: conf, evidence, teller: None, via: None, hops, acquired: now, worn: 0 },
    );
}

/// Seeds each resident's `Minds` with organic beliefs about their own trade/workplace and the trades,
/// workplaces, homes and goods of neighbours they have actually met (`familiarity > 0`).
pub fn seed_residents(minds: &mut Minds, world: &World, now: GameTime) {
    let own_conf = Unit::from_percent(95);
    for p in &world.people {
        if already_seeded(minds, p.id) {
            continue;
        }
        learn(minds, p.id, labour_claim(p.id, p.work), own_conf, Evidence::Witnessed, 0, now);
        if let Some(tc) = concepts::mcl_of_trade(&p.trade) {
            learn(minds, p.id, be_claim(p.id, tc, p.work), own_conf, Evidence::Witnessed, 0, now);
            for g_c in dict::inverse(tc, Rel::SoldBy) {
                learn(minds, p.id, sell_claim(p.id, g_c, p.work), own_conf, Evidence::Witnessed, 0, now);
            }
        }
        for other in &world.people {
            if other.id == p.id {
                continue;
            }
            let fam = minds.relation(p.id, other.id).familiarity;
            if fam == 0 {
                continue;
            }
            let conf = Unit::from_percent((45 + u16::from(fam) / 2).min(90) as u8);
            let (evidence, hops) = if fam >= 40 { (Evidence::Witnessed, 0) } else { (Evidence::Hearsay, 1) };
            learn(minds, p.id, labour_claim(other.id, other.work), conf, evidence, hops, now);
            if let Some(otc) = concepts::mcl_of_trade(&other.trade) {
                learn(minds, p.id, be_claim(other.id, otc, other.work), conf, evidence, hops, now);
                for g_c in dict::inverse(otc, Rel::SoldBy) {
                    learn(minds, p.id, sell_claim(other.id, g_c, other.work), conf, evidence, hops, now);
                }
            }
            if fam >= 30 {
                learn(minds, p.id, live_claim(other.id, other.home), conf, evidence, hops, now);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use world::Params;

    fn mentions_person(m: &Message, who: PersonId) -> bool {
        m.nodes.iter().any(|n| matches!(n, Node::En(Ent::Person(id)) if *id == who.0))
    }

    #[test]
    fn seed_residents_records_only_self_and_met_neighbours() {
        let world = genesis::generate(&Params { seed: 1, size: 44, people: 16, ..Params::default() });
        let mut minds = Minds::new(world.people.len() + 1);
        let me = world.people[0].id;
        let smith = world.people.iter().find(|p| p.id != me && p.trade == "smith").expect("a smith").id;
        let acquaintance = world
            .people
            .iter()
            .find(|p| p.id != me && p.id != smith && p.trade == "farmer")
            .expect("a farmer")
            .id;
        let stranger = world
            .people
            .iter()
            .find(|p| p.id != me && p.id != smith && p.id != acquaintance)
            .expect("a stranger")
            .id;

        minds.adjust(me, smith, 60, 0, 0);
        minds.adjust(me, acquaintance, 20, 0, 0);
        assert_eq!(minds.relation(me, stranger).familiarity, 0);

        let now = GameTime(8 * GameTime::HOUR);
        seed_residents(&mut minds, &world, now);

        let held = minds.held_of(me).to_vec();
        // Unmet stranger (`familiarity == 0`) must never appear in `me`'s `Minds`.
        assert!(
            !held.iter().any(|h| mentions_person(h.claim.message(), stranger)),
            "unmet stranger leaked into Minds"
        );

        // Own identity is seeded at 95% confidence with Witnessed evidence.
        assert!(held.iter().any(|h| {
            h.claim.is_wide()
                && h.confidence == Unit::from_percent(95)
                && h.evidence == Evidence::Witnessed
                && mentions_person(h.claim.message(), me)
        }));

        // Met smith (`fam == 60 >= 40`) has `Be`, `Labour`, `Live`, and `Sell` claims (e.g. `Axe`).
        let axe = legend::concept("Axe").expect("Axe");
        let sell = legend::concept("Sell").expect("Sell");
        let live = legend::concept("Live").expect("Live");
        assert!(held.iter().any(|h| {
            let m = h.claim.message();
            h.evidence == Evidence::Witnessed
                && h.confidence == Unit::from_percent(75)
                && mentions_person(m, smith)
                && matches!(m.nodes.first(), Some(Node::Ev { concept, .. }) if *concept == sell)
                && m.nodes.iter().any(|n| matches!(n, Node::En(Ent::Desc { concept, .. }) if *concept == axe))
        }));
        assert!(held.iter().any(|h| {
            let m = h.claim.message();
            mentions_person(m, smith) && matches!(m.nodes.first(), Some(Node::Ev { concept, .. }) if *concept == live)
        }));

        // Low-familiarity acquaintance (`fam == 20 < 30`) gets Hearsay trade/work/goods, but NOT home (`Live`).
        assert!(held.iter().any(|h| {
            h.evidence == Evidence::Hearsay
                && h.confidence == Unit::from_percent(55)
                && mentions_person(h.claim.message(), acquaintance)
        }));
        assert!(!held.iter().any(|h| {
            let m = h.claim.message();
            mentions_person(m, acquaintance)
                && matches!(m.nodes.first(), Some(Node::Ev { concept, .. }) if *concept == live)
        }));

        // Idempotency: calling `seed_residents` again adds nothing.
        let count_before = minds.held_of(me).len();
        seed_residents(&mut minds, &world, now);
        assert_eq!(minds.held_of(me).len(), count_before);
    }
}
