use super::*;

/// A head 12 wide and 8 high whose top is at (x, y).
fn head(x: i32, y: i32) -> Box4 {
    (x - 6, y, 12, 8)
}

/// The sizes of a full sign and of a half one.
const SIZES: [i32; 2] = [22, 13];

#[test]
fn a_sign_stands_over_its_head_while_nothing_is_there() {
    let chosen = choose((100, 50), &[], &[], SIZES, None).expect("a place");
    assert_eq!(chosen, (0, (89, 28, 22, 22)));
}

#[test]
fn the_nearer_of_two_one_behind_the_other_stands_its_sign_clear_of_the_farther_head() {
    // the farther head is where the nearer's sign would be
    let farther = head(100, 22);
    let (n, b) = choose((100, 50), &[farther], &[], SIZES, None).expect("a place");
    assert_ne!(n, 0);
    assert!(!meet(b, farther), "{b:?} over {farther:?}");
}

#[test]
fn three_in_a_column_have_no_sign_over_anothers_head_or_sign() {
    let heads = [head(100, 72), head(100, 50), head(100, 28)];
    let mut laid = Vec::new();
    for (i, h) in heads.iter().enumerate() {
        let others: Vec<Box4> = heads.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, b)| *b).collect();
        if let Some((_, b)) = choose((h.0 + 6, h.1), &others, &laid, SIZES, None) {
            assert!(others.iter().chain(&laid).all(|&o| !meet(b, o)), "{i}: {b:?}");
            laid.push(b);
        }
    }
    assert_eq!(laid.len(), 3, "{laid:?}");
}

#[test]
fn with_no_place_left_there_is_no_sign() {
    let wall = (0, 0, 200, 50);
    assert_eq!(choose((100, 50), &[wall], &[], SIZES, None), None);
    assert_eq!(choose((100, 50), &[wall], &[], SIZES, Some(0)), None);
}

#[test]
fn the_last_place_is_kept_while_it_fits_and_left_when_it_does_not() {
    assert_eq!(choose((100, 50), &[], &[], SIZES, Some(2)).map(|c| c.0), Some(2), "kept, though over the head is free");
    let at_right = (112, 30, 8, 8);
    let (n, b) = choose((100, 50), &[at_right], &[], SIZES, Some(2)).expect("a place");
    assert_ne!(n, 2);
    assert!(!meet(b, at_right));
}

#[test]
fn the_same_twice() {
    let others = [head(96, 30), head(120, 36)];
    let once = choose((100, 50), &others, &[], SIZES, None);
    assert_eq!(choose((100, 50), &others, &[], SIZES, None), once);
    assert_eq!(choose((100, 50), &others, &[], SIZES, once.map(|c| c.0)), once);
}

#[test]
fn in_the_game_the_sign_of_the_nearer_leaves_the_farther_head_seen() {
    let (mut laid_behind, mut tried) = (0, 0);
    for seed in 1..8 {
        let mut g = Game::new(&world::Params { seed, size: 44, people: 16, ..world::Params::default() });
        g.sim.advance(6 * 3600);
        let outdoors: Vec<PersonId> = (0..g.player.0).map(PersonId).filter(|&p| g.sim.bodies()[p.index()].inside().is_none()).collect();
        for who in outdoors {
            let (x, y) = g.feet(who);
            // the player stands a step behind: farther up the picture
            g.teleport(sim::Floor::Out, x, y - 150);
            g.marks.clear();
            g.marks.push((who, g.age + 1000));
            crate::view::settle(&mut g);
            let made = laid(&g);
            tried += 1;
            let (Some(s), Some(player)) = (made.iter().find(|s| s.who == who), head_box(&g, g.player)) else { continue };
            let side = side(s.u);
            assert!(!meet((s.x - side / 2, s.bottom - side, side, side), player), "seed {seed}, {who:?}: over {player:?}");
            laid_behind += 1;
        }
        if laid_behind >= 3 {
            break;
        }
    }
    assert!(laid_behind > 0, "no sign laid in {tried} scenes");
}
