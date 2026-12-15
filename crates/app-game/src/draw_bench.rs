//! A headless drawing benchmark: `cargo test -p app-game --release draw_bench -- --ignored --nocapture`.
//! It draws the street of seed 1 at 960x540 and prints the mean time of a whole frame.

use crate::game::Game;

#[test]
#[ignore]
fn draw_bench() {
    let mut g = Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() }, 32);
    g.sim.advance(9 * 3600);
    let mut frame = platform::Frame::new(960, 540);
    for round in 0..3 {
        let t = std::time::Instant::now();
        let n = 300;
        for i in 0..n {
            g.anim = round * 1000 + i;
            crate::view::frame(&mut frame, &mut g);
        }
        println!("draw_bench: {} frames, {:.1} us a frame", n, t.elapsed().as_secs_f64() * 1e6 / n as f64);
    }
}
