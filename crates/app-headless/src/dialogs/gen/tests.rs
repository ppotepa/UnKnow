use super::*;

const TEXT: &str = "intent job group=identity oracle=trade\nt What is your job?\nt What do you do?\nf And how long?\nintent price group=commerce oracle=price\nt How much is {good}?\n";

#[test]
fn the_catalogue_reads_and_noise_is_deterministic() {
    let v = parse_intents(TEXT).unwrap();
    assert_eq!((v.len(), v[0].says.len(), v[0].follows.len(), v[1].oracle), (2, 2, 1, Oracle::Price));
    assert!(parse_intents("intent x oracle=bogus\nt hi\n").is_err() && parse_intents("intent x oracle=topic\n").is_err());
    let a: Vec<(String, String)> = (0..20).map(|i| noisy("What is your name, please?", &[], false, &mut Rng(i as u64))).collect();
    let b: Vec<(String, String)> = (0..20).map(|i| noisy("What is your name, please?", &[], false, &mut Rng(i as u64))).collect();
    assert_eq!(a, b);
    assert!(a.iter().any(|x| x.0 != "What is your name, please?"), "some noise happens");
}

#[test]
fn the_wraps_fit_their_base_and_the_vocative_is_the_name() {
    let base = "What do you do?";
    assert_eq!(forms("opening", base, "Alta")[0], "So what do you do?");
    assert_eq!(forms("address", base, "Alta")[0], "Alta, what do you do?");
    assert_eq!(forms("address", base, "friend")[0], "friend, what do you do?");
    assert_eq!(forms("ending", "Who is it?", "Alta")[0], "Who is it then?");
    assert_eq!(forms("middle", base, "Alta").len(), 5);
    assert!(forms("middle", base, "Alta").contains(&"What do you actually do?".to_string()));
    assert!(forms("middle", base, "Alta").contains(&"What exactly do you do?".to_string()));
    assert!(forms("often", base, "Alta").contains(&"What do you usually do?".to_string()));
    assert!(forms("often", "How often do you feed the hens?", "Alta").is_empty());
    assert!(forms("middle", "Where is the smith?", "Alta").is_empty());
    assert_eq!(lower_first("I am a baker."), "I am a baker.");
    assert_eq!(lower_first("Do you have bread?"), "do you have bread?");
}

#[test]
fn a_wrap_is_chosen_by_the_rng_and_names_its_group() {
    let base = "Do you have bread?";
    let (g1, t1) = wrap(base, "Alta", &mut Rng(9));
    let (g2, t2) = wrap(base, "Alta", &mut Rng(9));
    assert_eq!((g1, &t1), (g2, &t2));
    assert!(GROUPS.contains(&g1) && forms(g1, base, "Alta").contains(&t1));
}

#[test]
fn the_invariance_sample_is_the_same_for_a_seed_and_each_base_has_its_wraps() {
    let intents = parse_intents(TEXT).unwrap();
    let facts: Vec<Facts> = VARIANTS.iter().map(|_| Facts { first: "Rosa".into(), ..Facts::default() }).collect();
    let (a, b) = (invariance_sample(&intents, &facts, 4, 6), invariance_sample(&intents, &facts, 4, 6));
    let texts = |s: &[Base]| s.iter().map(|x| (x.text.clone(), x.wraps.clone())).collect::<Vec<_>>();
    assert_eq!(texts(&a), texts(&b));
    assert!(a.iter().all(|s| s.wraps.len() >= 6 && s.wraps.iter().all(|(_, t)| !t.is_empty())));
    let (scenarios, who) = invariance_scenarios(&a);
    assert_eq!((scenarios.len(), who[0]), (a.iter().map(|s| s.wraps.len() + 1).sum::<usize>(), (0, "base")));
}

#[test]
fn slots_are_filled_from_the_world() {
    let f = Facts { places: vec![("Sarner Goods".into(), "store".into())], goods: vec![("bread".into(), 2)], people: vec![("Tom Ash".into(), "smith".into(), true)], ..Facts::default() };
    let mut r = Rng(3);
    let (t, s) = fill("Where is {place}? Know {person}? {good}?", &f, &mut r, None);
    assert!(t.starts_with("Where is Sarner Goods? Know Tom Ash?") && s.len() == 3, "{t}");
}
