//! Prints measurements of the generator at each native size: how many pixels and colours a
//! figure and a portrait use, and how many of 300 people have a different silhouette.

use art::people::{self, Facing, Person};
use std::collections::HashSet;

fn colours(c: &art::Cell) -> usize {
    c.px.iter().filter(|&&v| v != art::CLEAR).collect::<HashSet<_>>().len()
}

fn main() {
    let who = art::scene::woodcutter();
    for size in [16, 24, 32, 48] {
        let fig = people::figure(&who, Facing::Down, 0, 1, size);
        let por = people::portrait(&who, 1, 2 * size);
        let mut shapes = HashSet::new();
        let mut looks = HashSet::new();
        for seed in 0..300u64 {
            let p = Person::from_seed(seed);
            let f = people::figure(&p, Facing::Down, 0, seed, size);
            shapes.insert(f.px.iter().map(|&v| v != art::CLEAR).collect::<Vec<_>>());
            looks.insert(f.px);
        }
        println!(
            "size {size}: figure {}x{} visible {} px, {} colours; portrait {}x{} {} colours; of 300 people {} silhouettes, {} different figures",
            fig.w, fig.h, fig.visible(), colours(&fig), por.w, por.h, colours(&por), shapes.len(), looks.len()
        );
    }
}
