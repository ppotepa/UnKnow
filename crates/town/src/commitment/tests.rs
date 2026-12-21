use super::*;

fn holdings() -> Vec<Holdings> {
    let mut h = vec![Holdings::default(); 4];
    h[0].coins = 20;
    h[1].coins = 2;
    h[0].add(Item::Bread, 2);
    h[2].add(Item::Hide, 1);
    h
}

fn offer(id: u32) -> Offer {
    Offer {
        id: CommitmentId(id), guest: PersonId(0), host: PersonId(1), home: PlaceId(7),
        condition: Condition::StayThrough(GameTime(100)),
        contributions: vec![Contribution { payer: PersonId(0), asset: Asset::Coins(10) }],
    }
}

#[test]
fn rent_is_escrowed_and_paid_once_on_fulfillment() {
    let mut h = holdings();
    let mut ledger = Ledger::default();
    ledger.accept(&mut h, offer(1)).unwrap();
    assert_eq!((h[0].coins, h[1].coins), (10, 2));
    assert_eq!(ledger.settle(&mut h, CommitmentId(1), GameTime(99), Resolution::Fulfilled), Err(Error::TooEarly));
    assert_eq!((h[0].coins, h[1].coins), (10, 2));
    ledger.settle(&mut h, CommitmentId(1), GameTime(100), Resolution::Fulfilled).unwrap();
    assert_eq!((h[0].coins, h[1].coins), (10, 12));
    assert_eq!(ledger.settle(&mut h, CommitmentId(1), GameTime(100), Resolution::Fulfilled), Err(Error::NotActive));
    assert_eq!((h[0].coins, h[1].coins), (10, 12));
}

#[test]
fn sponsor_goods_are_held_and_conditional_bread_is_delivered_later() {
    let mut h = holdings();
    let mut o = offer(1);
    o.condition = Condition::Deliver { payer: PersonId(0), item: Item::Bread, count: 1, by: GameTime(50) };
    o.contributions.push(Contribution { payer: PersonId(2), asset: Asset::Goods { item: Item::Hide, count: 1 } });
    let mut ledger = Ledger::default();
    ledger.accept(&mut h, o).unwrap();
    assert_eq!((h[0].coins, h[0].count(Item::Bread), h[2].count(Item::Hide)), (10, 2, 0));
    ledger.settle(&mut h, CommitmentId(1), GameTime(50), Resolution::Fulfilled).unwrap();
    assert_eq!((h[0].count(Item::Bread), h[1].coins, h[1].count(Item::Bread), h[1].count(Item::Hide)), (1, 12, 1, 1));
    assert_eq!(h[2].count(Item::Hide), 0);
}

#[test]
fn conditional_delivery_needs_no_upfront_contribution_and_is_atomic() {
    let mut h = holdings();
    let mut o = offer(1);
    o.contributions.clear();
    o.condition = Condition::Deliver { payer: PersonId(0), item: Item::Bread, count: 1, by: GameTime(50) };
    let mut ledger = Ledger::default();
    ledger.accept(&mut h, o).unwrap();
    h[1].counts[Item::Bread as usize] = u16::MAX;
    let before = h.clone();
    assert_eq!(ledger.settle(&mut h, CommitmentId(1), GameTime(50), Resolution::Fulfilled), Err(Error::Overflow));
    assert_eq!(h, before);
    assert_eq!(ledger.get(CommitmentId(1)).unwrap().status, Status::Accepted);
}

#[test]
fn breach_and_expiry_refund_once() {
    let mut h = holdings();
    let mut ledger = Ledger::default();
    ledger.accept(&mut h, offer(1)).unwrap();
    ledger.settle(&mut h, CommitmentId(1), GameTime(50), Resolution::Breached).unwrap();
    assert_eq!(h[0].coins, 20);
    assert_eq!(ledger.expire(&mut h, GameTime(101)).unwrap(), Vec::<CommitmentId>::new());

    let mut o = offer(2);
    o.home = PlaceId(8);
    ledger.accept(&mut h, o).unwrap();
    assert_eq!(ledger.expire(&mut h, GameTime(100)).unwrap(), Vec::<CommitmentId>::new());
    assert_eq!(ledger.expire(&mut h, GameTime(101)).unwrap(), vec![CommitmentId(2)]);
    assert_eq!(h[0].coins, 20);
    assert_eq!(ledger.expire(&mut h, GameTime(200)).unwrap(), Vec::<CommitmentId>::new());
}

#[test]
fn failed_acceptance_is_atomic_and_slots_are_unique() {
    let mut h = holdings();
    let mut ledger = Ledger::default();
    let before = h.clone();
    let mut poor = offer(1);
    poor.contributions[0].asset = Asset::Coins(21);
    assert_eq!(ledger.accept(&mut h, poor), Err(Error::Insufficient));
    assert_eq!(h, before);
    ledger.accept(&mut h, offer(1)).unwrap();
    assert_eq!(ledger.accept(&mut h, offer(2)), Err(Error::SlotTaken));
    assert!(ledger.occupied(PlaceId(7)));
    assert!(!ledger.occupied(PlaceId(9)));
}

#[test]
fn reassign_is_atomic_and_releases_old_slot_only_after_success() {
    let mut h = holdings();
    let mut ledger = Ledger::default();
    ledger.accept(&mut h, offer(1)).unwrap();
    let mut other = offer(2);
    other.home = PlaceId(8);
    ledger.accept(&mut h, other).unwrap();
    assert_eq!(ledger.reassign(&h, CommitmentId(1), PersonId(3), PlaceId(8)), Err(Error::SlotTaken));
    assert_eq!(ledger.get(CommitmentId(1)).unwrap().offer.host, PersonId(1));
    ledger.reassign(&h, CommitmentId(1), PersonId(3), PlaceId(9)).unwrap();
    assert!(!ledger.occupied(PlaceId(7)));
    assert!(ledger.occupied(PlaceId(9)));
}

#[test]
fn payout_overflow_and_invalid_terms_do_not_change_state() {
    let mut h = holdings();
    let mut ledger = Ledger::default();
    let mut o = offer(1);
    o.contributions[0].payer = PersonId(3);
    o.contributions[0].asset = Asset::Coins(u32::MAX);
    h[3].coins = u32::MAX;
    ledger.accept(&mut h, o).unwrap();
    h[1].coins = u32::MAX;
    let before = h.clone();
    assert_eq!(ledger.settle(&mut h, CommitmentId(1), GameTime(100), Resolution::Fulfilled), Err(Error::Overflow));
    assert_eq!(h, before);
    assert_eq!(ledger.get(CommitmentId(1)).unwrap().status, Status::Accepted);

    let mut invalid = offer(2);
    invalid.home = PlaceId(8);
    invalid.condition = Condition::Deliver { payer: PersonId(2), item: Item::Tonic, count: 1, by: GameTime(100) };
    assert_eq!(ledger.accept(&mut h, invalid), Err(Error::InvalidCondition));
}

#[test]
fn digest_covers_terms_status_and_escrow() {
    let h = holdings();
    let mut a = Ledger::default();
    let mut b = Ledger::default();
    a.accept(&mut h.clone(), offer(1)).unwrap();
    let mut different = offer(1);
    different.home = PlaceId(8);
    b.accept(&mut h.clone(), different).unwrap();
    assert_ne!(a.digest(), b.digest());
}

// ---- feeling a pact (packet E1) ----

fn town() -> (sim::Sim, overmind::Society, crate::Board) {
    let world = genesis::generate(&world::Params { seed: 1, size: 44, people: 6, ..world::Params::default() });
    let board = crate::Board::on_square(&world);
    let sim = sim::Sim::new(world);
    let people: Vec<_> = sim.world().people.iter().map(|p| overmind::Persona { sheet: p.sheet, temperament: p.temperament }).collect();
    (sim, overmind::Society::new(people), board)
}

fn promise(guest: u32, host: u32) -> Offer {
    Offer {
        id: CommitmentId(1), guest: PersonId(guest), host: PersonId(host), home: PlaceId(3),
        condition: Condition::Deliver { payer: PersonId(guest), item: Item::Bread, count: 1, by: GameTime(1000) },
        contributions: Vec::new(),
    }
}

fn end(resolution: Resolution) -> (Pact, sim::Sim, overmind::Society, crate::Board) {
    let (sim, mut soc, board) = town();
    soc.goods[1].add(Item::Bread, 1);
    let mut ledger = Ledger::default();
    ledger.accept(&mut soc.goods, promise(1, 0)).unwrap();
    ledger.settle(&mut soc.goods, CommitmentId(1), GameTime(500), resolution).unwrap();
    (ledger.get(CommitmentId(1)).unwrap().clone(), sim, soc, board)
}

#[test]
fn a_broken_promise_hurts_the_one_promised_and_not_the_breaker() {
    use overmind::affect::Channel;
    let (pact, mut sim, mut soc, mut board) = end(Resolution::Breached);
    soc.enable_affect();
    let (host, guest) = (PersonId(0), PersonId(1));
    let rest = soc.affect.as_ref().unwrap().feelings.clone();
    let (t_host, t_guest) = (sim.tension(host), sim.tension(guest));
    let view = soc.relation_view(host, guest).unwrap();
    let mut cx = crate::Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
    assert!(feel_pact(&mut cx, &pact));
    let after = cx.soc.relation_view(host, guest).unwrap();
    assert!(after.trust < view.trust && after.reliability < view.reliability);
    assert!(cx.soc.minds.relation(host, guest).trust < 0);
    let a = cx.soc.affect_of(host, cx.sim.tension(host)).unwrap();
    assert!(a.percent(Channel::Sadness) > 0, "sadness {}", a.percent(Channel::Sadness));
    assert!(cx.sim.tension(host).irritability > t_host.irritability, "frustration is the sim's irritability");
    // The breaker perceived nothing.
    assert_eq!(cx.soc.affect.as_ref().unwrap().feelings[guest.index()], rest[guest.index()]);
    assert_eq!(cx.sim.tension(guest), t_guest);
    assert_eq!(cx.soc.relation_view(guest, host).unwrap(), overmind::affect::assemble_relation(cx.soc.minds.relation(guest, host), &overmind::affect::Extra::NONE));
}

#[test]
fn a_kept_promise_builds_trust_and_with_affect_off_nothing_happens() {
    let (pact, mut sim, mut soc, mut board) = end(Resolution::Fulfilled);
    let mut cx = crate::Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
    assert!(!feel_pact(&mut cx, &pact), "off: nothing is felt");
    assert_eq!(cx.soc.minds.relation(PersonId(0), PersonId(1)).trust, 0);
    cx.soc.enable_affect();
    assert!(feel_pact(&mut cx, &pact));
    let r = cx.soc.relation_view(PersonId(0), PersonId(1)).unwrap();
    assert!(r.trust > kernel::fx::Fx::ZERO && r.reliability > kernel::fx::Fx::ZERO);
    let active = Pact { status: Status::Accepted, ..pact };
    assert!(!feel_pact(&mut cx, &active), "a pact still running is nothing to feel");
}

#[test]
fn an_expired_offer_cannot_be_accepted_and_changes_nothing() {
    let mut h = holdings();
    let mut ledger = Ledger::default();
    let o = offer(1);
    assert_eq!(ledger.accept_at(&mut h, o.clone(), GameTime(101), &o), Err(Error::Expired));
    assert_eq!((h[0].coins, ledger.pacts().len()), (20, 0), "no coin was held and no slot taken");
    ledger.accept_at(&mut h, o.clone(), GameTime(100), &o).unwrap();
    assert_eq!(h[0].coins, 10);
}

#[test]
fn changed_terms_need_fresh_consent() {
    let mut h = holdings();
    let mut ledger = Ledger::default();
    let agreed = offer(1);
    let mut dearer = agreed.clone();
    dearer.contributions = vec![Contribution { payer: PersonId(0), asset: Asset::Coins(15) }];
    assert_eq!(ledger.accept_at(&mut h, dearer.clone(), GameTime(10), &agreed), Err(Error::Changed));
    assert_eq!((h[0].coins, ledger.pacts().len()), (20, 0));
    // Consent to the new terms is consent to those: they go through.
    ledger.accept_at(&mut h, dearer.clone(), GameTime(10), &dearer).unwrap();
    assert_eq!(h[0].coins, 5);
}
