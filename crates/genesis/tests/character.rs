//! Packet 5S5: the eleven further traits are drawn per person from the seed.

use genesis::generate;
use world::Params;

#[test]
fn traits_are_deterministic_in_range_and_vary() {
    let mut sums = [0u32; 11];
    let mut n = 0u32;
    let mut seen_low = [false; 11];
    let mut seen_high = [false; 11];
    for seed in 1..=50u64 {
        let a = generate(&Params { seed, ..Params::default() });
        let b = generate(&Params { seed, ..Params::default() });
        for (p, q) in a.people.iter().zip(&b.people) {
            assert_eq!(p.character, q.character, "seed {seed}");
            for (k, v) in p.character.values().into_iter().enumerate() {
                assert!(v <= 100, "seed {seed} trait {k} = {v}");
                sums[k] += v as u32;
                seen_low[k] |= v < 25;
                seen_high[k] |= v > 75;
            }
            n += 1;
        }
    }
    for k in 0..11 {
        let mean = sums[k] / n;
        assert!((42..=58).contains(&mean), "trait {k} mean {mean}");
        assert!(seen_low[k] && seen_high[k], "trait {k} never reaches both ends");
    }
}

#[test]
fn people_differ_in_traits_within_a_town() {
    let w = generate(&Params { seed: 1, ..Params::default() });
    let first = w.people[0].character;
    assert!(w.people.iter().any(|p| p.character != first));
}
