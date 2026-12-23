//! Organic resident knowledge seeding into `know::Minds` (stage 9, 9S1b/9S2).
use crate::{canon_claims, concepts};
use kernel::{draw_below, stream, GameTime, PersonId, PlaceId, Unit};
use know::claim::Claim;
use know::{Draw, Held, Minds};
use world::canon::{Canon, CanonKind, Fact, Reality, Rel as CanonRel, Subject};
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

/// Separates the draws of who knows a fact of the canon, and by how many tellings, from every other use of the stream.
const KNOWS: u64 = 0x4341_4E4B;
const TELLINGS: u64 = 0x4341_5448;
/// What a telling leaves of the confidence: by one, two and three tellings between the source and the holder.
const BY_TELLINGS: [u8; 3] = [90, 65, 40];
/// A legend or a rare creature is held no more surely than this.
const LEGEND_CAP: u8 = 55;

/// Separates the draw of how much of a tale a person holds.
const TOLD_SO_FAR: u64 = 0x5441_4C50;
/// The familiarity from which a neighbour has heard where someone comes from.
const CLOSE: u8 = 40;

/// Whether `p` is one of those a forebear is kin of: the forebear's facts are certain for them.
fn descends(canon: &Canon, f: &Fact, p: PersonId) -> bool {
    let Subject::Canon(s) = f.subject else { return false };
    canon.facts_of(Subject::Canon(s)).any(|k| matches!(k.rel, CanonRel::KinOf { who, .. } if who == p))
}

/// Whose own life a fact is part of: the one born or gone away, or the children of a parent. Empty for any other fact.
fn life_owners(canon: &Canon, f: &Fact) -> Vec<PersonId> {
    match (f.rel, f.subject) {
        (CanonRel::BornIn | CanonRel::Left, Subject::Person(p)) => vec![p],
        (_, Subject::Canon(id)) if canon.entry(id).is_some_and(|e| e.concept == "Parent") => canon
            .facts_of(Subject::Canon(id))
            .filter_map(|k| match k.rel {
                CanonRel::KinOf { who, .. } => Some(who),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// How `me` holds a fact of the lives of `owners`: the own life, the household's, or a close neighbour's birth and leaving.
fn life_held(minds: &Minds, world: &World, me: PersonId, f: &Fact, owners: &[PersonId]) -> Option<(Evidence, u8, u8)> {
    let public = matches!(f.rel, CanonRel::BornIn | CanonRel::Left);
    if owners.contains(&me) {
        // Nobody remembers being born: it was told.
        return Some(if f.rel == CanonRel::BornIn { (Evidence::Told, 1, 90) } else { (Evidence::Witnessed, 0, 95) });
    }
    if owners.iter().any(|&o| world.bio(o).is_some_and(|b| b.kin.iter().any(|(k, _)| *k == me))) {
        return Some((Evidence::Told, 1, 90));
    }
    (public && owners.iter().any(|&o| minds.relation(me, o).familiarity >= CLOSE)).then_some((Evidence::Hearsay, 1, 65))
}

/// True for the tale of a legend or of a rare creature: it has no teller, and is held as a legend.
fn legendary(canon: &Canon, f: &Fact) -> bool {
    let Subject::Canon(s) = f.subject else { return false };
    canon.entry(s).is_some_and(|e| e.kind == CanonKind::Legend || e.reality == Reality::Rare)
}

/// The chance in percent that a person knows a fact: how widely it is known, and a plus for a keeper (who meets travellers)
/// for what lies far off and for the old. A fact about one's own forebear is always known, and no one else's by that.
fn chance_to_know(canon: &Canon, p: &world::Person, f: &Fact) -> u32 {
    if matches!(f.rel, CanonRel::KinOf { .. } | CanonRel::Saw) && descends(canon, f, p.id) {
        return 100;
    }
    let mut pct = u32::from(f.reach);
    let far = matches!(f.subject, Subject::Canon(id) if canon.entry(id).is_some_and(|e| e.reality == Reality::Offstage));
    if far && matches!(p.trade.as_str(), "keeper" | "stallkeeper") {
        pct += 40;
    }
    if p.age >= 60 {
        pct += 20;
    }
    pct.min(100)
}

/// Seeds each resident with what they know of the canon (docs/lingua.md section 22.16): nobody knows all of it. Each fact
/// reaches a person by a draw of the seed, the person and the fact. What a person knows of their own forebear is told by
/// that forebear; a life (birth, leaving, a parent) is held by its owner, the household and close neighbours only; a tale
/// is held from its beginning by those who know its title; the rest is hearsay from one to three tellings away, each telling after the first wearing the claim and
/// lowering the confidence. A legend is held no more than 55%. Call it once, with the `canon` switch on.
pub fn seed_canon(minds: &mut Minds, world: &World, now: GameTime) {
    let canon = &world.canon;
    let seed = world.params.seed;
    let today = now.day() as u32;
    for p in &world.people {
        for f in &canon.facts {
            let owners = life_owners(canon, f);
            if !owners.is_empty() {
                if let Some((evidence, hops, percent)) = life_held(minds, world, p.id, f, &owners) {
                    let claim = canon_claims::claim_of(canon, f);
                    learn(minds, p.id, claim, Unit::from_percent(percent), evidence, hops, now);
                }
                continue;
            }
            // A part of a tale is held with its tale, below.
            if canon.tale_with(f.id).is_some() {
                continue;
            }
            let pct = chance_to_know(canon, p, f);
            if draw_below(seed, stream::CANON, u64::from(p.id.0), u64::from(f.id), KNOWS, 100) >= pct {
                continue;
            }
            let Some(mut message) = canon_claims::message_of(canon, f) else { continue };
            let legend = legendary(canon, f);
            if legend {
                message.source = Source::Legend;
            }
            let Ok(mut claim) = Claim::try_from_message_wide(&message.canonical()) else { continue };
            if matches!(f.rel, CanonRel::KinOf { .. } | CanonRel::Saw) && descends(canon, f, p.id) {
                learn(minds, p.id, Some(claim), Unit::from_percent(BY_TELLINGS[0]), Evidence::Told, 1, now);
                continue;
            }
            let hops = 1 + draw_below(seed, stream::CANON, u64::from(p.id.0), u64::from(f.id), TELLINGS, 3) as u8;
            let wits = p.sheet.attribute(world::Attribute::Wits);
            for h in 2..=u64::from(hops) {
                let d = Draw { seed, who: p.id, salt: (u64::from(f.id) << 8) | h };
                claim = minds.worn_in_telling_claim(&claim, wits, d, today);
            }
            let mut percent = BY_TELLINGS[usize::from(hops) - 1];
            if legend {
                percent = percent.min(LEGEND_CAP);
            }
            learn(minds, p.id, Some(claim), Unit::from_percent(percent), Evidence::Hearsay, hops, now);
        }
        seed_tales(minds, world, p, now);
    }
}

/// Whoever knows the title of a legend holds its tale from the beginning, whole or in part, as something "they say".
fn seed_tales(minds: &mut Minds, world: &World, p: &world::Person, now: GameTime) {
    let canon = &world.canon;
    let seed = world.params.seed;
    let me = u64::from(p.id.0);
    for tale in &canon.tales {
        let Some(title) = canon.facts_of(Subject::Canon(tale.legend)).find(|f| f.rel == CanonRel::Exists) else { continue };
        if draw_below(seed, stream::CANON, me, u64::from(title.id), KNOWS, 100) >= chance_to_know(canon, p, title) {
            continue;
        }
        let parts = canon_claims::tale_messages(canon, tale.legend);
        let legend = u64::from(tale.legend.0);
        let known = 1 + draw_below(seed, stream::CANON, me, legend, TOLD_SO_FAR, parts.len() as u32) as usize;
        let hops = 1 + draw_below(seed, stream::CANON, me, legend, TELLINGS, 3) as u8;
        let percent = BY_TELLINGS[usize::from(hops) - 1].min(LEGEND_CAP);
        for mut message in parts.into_iter().take(known) {
            message.source = Source::Legend;
            let claim = Claim::try_from_message_wide(&message.canonical()).ok();
            learn(minds, p.id, claim, Unit::from_percent(percent), Evidence::Hearsay, hops, now);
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
