use super::*;
use kernel::Unit;
use overmind::{Persona, Society};
use world::{Params, Sheet, Temperament};

fn town(seed: u64) -> (World, Society) {
    let world = genesis::generate(&Params {
        seed,
        size: 44,
        people: 16,
        ..Params::default()
    });
    let half = Unit::HALF;
    let player = Persona {
        sheet: Sheet::new(
            [5; 7],
            [world::Skill::Speak, world::Skill::Read, world::Skill::Charm],
        ),
        temperament: Temperament {
            openness: half,
            discipline: half,
            sociability: half,
            warmth: half,
            neuroticism: half,
        },
    };
    let society = Society::from_world(&world, player, GameTime(60 * GameTime::DAY));
    (world, society)
}

fn player_goods(society: &Society) -> Vec<Holdings> {
    let mut goods = society.goods.clone();
    let player = goods.last_mut().unwrap();
    player.coins = 40;
    player.add(Item::Bread, 1);
    goods
}

fn bell() -> GameTime {
    GameTime(60 * GameTime::DAY + 8 * GameTime::HOUR)
}

#[test]
fn ended_arrangements_are_felt_once_by_the_host_and_only_with_affect_on() {
    use overmind::affect::Channel;
    let (world, mut society) = town(1);
    let mut goods = player_goods(&society);
    let guest = PersonId(1);
    let host = PersonId(0);
    let mut winter = Winter::new(&world, &goods, PersonId(world.people.len() as u32), bell());
    winter.guest = guest;
    winter.hosts[Route::Bread.index()] = Some(host);
    winter.hosts[Route::Promise.index()] = Some(host);
    winter.homes[host.index()] = Some(world.people[0].home);
    goods[guest.index()].add(Item::Bread, 2);
    let now = GameTime(bell().0 - 100);
    let mut sim = sim::Sim::new(world);
    let mut board = crate::Board::on_square(sim.world());
    let before_hash = {
        let mut h = Hash64::new();
        winter.hash_into(&mut h);
        h.finish()
    };
    assert!(winter.accept(&mut goods, Route::Promise, true, now));
    assert!(winter.take_ended().is_empty());
    winter.close(&mut goods, bell());
    let mut off = winter.clone();
    {
        let mut cx = crate::Ctx { sim: &mut sim, soc: &mut society, board: &mut board };
        assert_eq!(off.feel_ended(&mut cx), 0, "affect off: nothing is felt");
    }
    assert_ne!(before_hash, 0);
    society.enable_affect();
    let view = society.relation_view(host, guest).unwrap();
    let mut cx = crate::Ctx { sim: &mut sim, soc: &mut society, board: &mut board };
    assert_eq!(winter.feel_ended(&mut cx), 1);
    let after = cx.soc.relation_view(host, guest).unwrap();
    assert!(after.trust < view.trust && after.reliability < view.reliability);
    assert!(cx.soc.affect_of(host, cx.sim.tension(host)).unwrap().percent(Channel::Sadness) > 0);
    assert_eq!(winter.feel_ended(&mut cx), 0, "each ending is felt once");
}

#[test]
fn a_kept_stay_is_felt_as_a_kept_promise() {
    let (world, mut society) = town(1);
    let mut goods = player_goods(&society);
    let (host, guest) = (PersonId(0), PersonId(1));
    let mut winter = Winter::new(&world, &goods, PersonId(world.people.len() as u32), bell());
    winter.guest = guest;
    winter.hosts[Route::Bread.index()] = Some(host);
    winter.homes[host.index()] = Some(world.people[0].home);
    goods[guest.index()].add(Item::Bread, 2);
    assert!(winter.accept(&mut goods, Route::Bread, true, GameTime(bell().0 - 100)));
    winter.close(&mut goods, bell());
    let mut sim = sim::Sim::new(world);
    let mut board = crate::Board::on_square(sim.world());
    society.enable_affect();
    let view = society.relation_view(host, guest).unwrap();
    let mut cx = crate::Ctx { sim: &mut sim, soc: &mut society, board: &mut board };
    assert_eq!(winter.feel_ended(&mut cx), 1);
    let after = cx.soc.relation_view(host, guest).unwrap();
    assert!(after.trust > view.trust);
}

#[test]
fn a_player_guests_broken_stay_is_felt_by_the_host_only() {
    use overmind::affect::Channel;
    let (world, mut society) = town(1);
    let mut goods = player_goods(&society);
    let guest = PersonId(world.people.len() as u32);
    let mut winter = Winter::new(&world, &goods, guest, bell());
    let host = winter.host(Route::Promise).unwrap();
    assert!(winter.accept(&mut goods, Route::Promise, true, GameTime(bell().0 - 100)));
    winter.close(&mut goods, bell());
    let mut sim = sim::Sim::new(world);
    let mut board = crate::Board::on_square(sim.world());
    let mut off = winter.clone();
    {
        let mut cx = crate::Ctx { sim: &mut sim, soc: &mut society, board: &mut board };
        assert_eq!(off.feel_ended(&mut cx), 0, "affect off: nothing is felt");
    }
    let off_hash = society.hash();
    society.enable_affect();
    let mut cx = crate::Ctx { sim: &mut sim, soc: &mut society, board: &mut board };
    assert_eq!(winter.feel_ended(&mut cx), 1);
    assert!(cx.soc.affect_of(host, cx.sim.tension(host)).unwrap().percent(Channel::Sadness) > 0);
    assert_ne!(off_hash, cx.soc.hash(), "the host's feelings changed the society");
}

#[test]
fn four_funded_routes_exist_in_the_demo_seed_sweep() {
    for seed in 1..=128 {
        let (world, society) = town(seed);
        let goods = player_goods(&society);
        let guest = PersonId(world.people.len() as u32);
        let winter = Winter::new(&world, &goods, guest, bell());
        for route in [Route::Bread, Route::Rent, Route::Sponsor, Route::Promise] {
            assert!(winter.host(route).is_some(), "seed {seed}, {route:?}");
        }
        let bread_host = winter.host(Route::Bread).unwrap();
        let sponsor_host = winter.host(Route::Sponsor).unwrap();
        let sponsor = winter.sponsor().unwrap();
        assert_ne!(
            world.people[bread_host.index()].home,
            world.people[sponsor_host.index()].home,
            "seed {seed}"
        );
        assert_ne!(sponsor, bread_host, "seed {seed}");
        assert_ne!(sponsor, sponsor_host, "seed {seed}");
        assert_ne!(
            world.people[sponsor.index()].work,
            world.people[sponsor.index()].home,
            "seed {seed}"
        );
    }
}

#[test]
fn promise_is_conditional_and_cannot_be_replaced_after_delivery() {
    let (world, society) = town(1);
    let mut goods = player_goods(&society);
    let guest = PersonId(world.people.len() as u32);
    let mut winter = Winter::new(&world, &goods, guest, bell());
    assert!(!winter.accept(&mut goods, Route::Promise, true, bell()));
    assert!(winter.accept(&mut goods, Route::Promise, true, GameTime(bell().0 - 1)));
    assert_eq!(winter.place(), None);
    assert!(winter.pledged());
    winter.close(&mut goods, GameTime(bell().0 - 1));
    assert!(winter.pledged());
    assert!(winter.deliver(&mut goods, bell()));
    assert!(winter.place().is_some());
    assert!(!winter.pledged());
    assert!(!winter.accept(&mut goods, Route::Bread, true, GameTime(bell().0 - 1)));
}

#[test]
fn rent_reserves_host_bread_and_prepaid_bread_is_atomic() {
    let (world, society) = town(2);
    let mut goods = player_goods(&society);
    let guest = PersonId(world.people.len() as u32);
    let mut winter = Winter::new(&world, &goods, guest, bell());
    let rent_host = winter.host(Route::Rent).unwrap();
    let bread_before = goods[rent_host.index()].count(Item::Bread);
    assert!(winter.accept(&mut goods, Route::Rent, true, GameTime(bell().0 - 1)));
    assert_eq!(
        goods[rent_host.index()].count(Item::Bread),
        bread_before - 1
    );
    assert_eq!(goods[guest.index()].coins, 10);
    winter.close(&mut goods, GameTime(bell().0 - 1));
    assert_eq!(
        goods[rent_host.index()].count(Item::Bread),
        bread_before - 1
    );
    winter.close(&mut goods, bell());
    assert_eq!(
        goods[rent_host.index()].count(Item::Bread),
        bread_before - 1
    );
    assert_eq!(
        goods[rent_host.index()].coins,
        society.goods[rent_host.index()].coins + RENT
    );

    let mut winter = Winter::new(&world, &player_goods(&society), guest, bell());
    let mut goods = player_goods(&society);
    let bread_host = winter.host(Route::Bread).unwrap();
    let sponsor_host = winter.host(Route::Sponsor).unwrap();
    let sponsor = winter.sponsor().unwrap();
    let sponsor_bread = goods[sponsor.index()].count(Item::Bread);
    assert!(winter.accept(&mut goods, Route::Bread, true, GameTime(bell().0 - 1)));
    assert_eq!(goods[guest.index()].count(Item::Bread), 0);
    assert!(winter.accept(&mut goods, Route::Sponsor, true, GameTime(bell().0 - 1)));
    assert_eq!(goods[guest.index()].count(Item::Bread), 1);
    assert_eq!(goods[sponsor.index()].count(Item::Bread), sponsor_bread - 1);
    assert_eq!(winter.route(), Some(Route::Sponsor));
    assert_eq!(
        winter.place(),
        Some(world.people[sponsor_host.index()].home)
    );
    assert_ne!(
        world.people[bread_host.index()].home,
        world.people[sponsor_host.index()].home
    );
    winter.close(&mut goods, bell());
    assert_eq!(
        goods[sponsor_host.index()].count(Item::Bread),
        society.goods[sponsor_host.index()].count(Item::Bread) + 1
    );
}

/// The stay is taken through the ledger's own term check (`accept_at`): a term that has passed makes no pact, and one
/// just before it makes one with the terms the guest chose.
#[test]
fn a_stay_is_accepted_through_the_ledger_with_the_terms_the_guest_chose() {
    let (world, society) = town(1);
    let mut goods = player_goods(&society);
    let (host, guest) = (PersonId(0), PersonId(1));
    let mut winter = Winter::new(&world, &goods, PersonId(world.people.len() as u32), bell());
    winter.guest = guest;
    winter.hosts[Route::Bread.index()] = Some(host);
    winter.homes[host.index()] = Some(world.people[0].home);
    goods[guest.index()].add(Item::Bread, 2);
    assert!(!winter.accept(&mut goods, Route::Bread, true, bell()), "at the bell the term has passed");
    assert!(winter.pact.is_none(), "no pact was made");
    assert!(winter.accept(&mut goods, Route::Bread, true, GameTime(bell().0 - 1)));
    let pact = winter.ledger.get(winter.pact.expect("a pact")).expect("the pact is in the ledger");
    assert!(pact.is_active());
}
