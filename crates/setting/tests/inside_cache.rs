//! The solids that were used last are those that are kept.
use scenery::scene::{misses, solid_of};
use solid::Val;

fn barrel(seed: u32) -> Val {
    let mut d = Val::map();
    d.set("kind", "barrel").set("seed", f64::from(seed));
    d
}

#[test]
fn inside_a_solid_in_use_outlives_many_others() {
    let mine = barrel(1);
    assert!(solid_of(&mine).is_some());
    for seed in 2..600 {
        solid_of(&barrel(seed));
        let made = misses();
        solid_of(&mine);
        assert_eq!(misses(), made, "made anew after {seed} others");
    }
    let made = misses();
    solid_of(&barrel(2));
    assert_eq!(misses(), made + 1, "one not used for long is gone");
}
