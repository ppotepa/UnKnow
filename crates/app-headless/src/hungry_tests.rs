use super::*;

/// Packet 2S9: the `hungry` line counts the people at hunger `town::living::HUNGRY` or more, and
/// prints nothing when the living world is off.
#[test]
fn the_hungry_count_is_none_without_the_living_world_and_counts_the_hungry_with_it() {
    let params = Params { seed: 1, size: 64, people: 30, ..Params::default() };
    let mut off = Town::new(&params, Journal::off(), None);
    off.run_days(1);
    assert_eq!(hungry_count(&off), None);
    let mut on = Town::new(&params, Journal::off(), None);
    on.enable_living();
    on.run_days(3);
    let (hungry, people) = hungry_count(&on).expect("the living world is on");
    assert_eq!(people, 30);
    let living = on.life.living().expect("living");
    let direct = on.sim.world().people.iter().filter(|p| living.hunger(p.id) >= town::living::HUNGRY).count();
    assert_eq!(hungry, direct);
    assert!(hungry <= people);

    let departed = on.sim.world().people[0].id;
    let living = on.life.living_mut().expect("living");
    living.set_hunger(departed, 85);
    living.remove_person(departed);
    on.run_days(1);
    let living = on.life.living().expect("living");
    assert_eq!(living.hunger(departed), 85);
    let (hungry, people) = hungry_count(&on).unwrap();
    assert_eq!(people, 29);
    assert_eq!(hungry, on.sim.world().people.iter()
        .filter(|p| p.id != departed && living.hunger(p.id) >= town::living::HUNGRY)
        .count());
}
