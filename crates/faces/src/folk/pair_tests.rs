use super::pose::{Pose, Spec};
use super::*;
use art::people::{Action, Person};

/// The gaps two may stand at, in metres.
const GAPS: [f64; 4] = [0.8, 1.2, 1.7, 2.2];

/// What the two hold toward each other in the pairs looked at: friends, strangers, one afraid, one hostile.
fn ties() -> [[Bond; 2]; 4] {
    let plain = Bond::default();
    let friend = Bond { familiarity: 80.0, liking: 80.0, trust: 70.0, respect: 40.0, ..plain };
    let afraid = Bond { familiarity: 30.0, liking: -20.0, trust: -40.0, fear: 80.0, ..plain };
    let hostile = Bond { familiarity: 30.0, liking: -60.0, trust: -50.0, hostility: 80.0, resentment: 60.0, ..plain };
    [[friend; 2], [plain; 2], [afraid, plain], [plain, hostile]]
}

/// Twelve pairs of different people.
fn folk_of() -> Vec<Known> {
    (0..24).map(|i| Known::new(&Person::from_seed(i * 11 + 3), i)).collect()
}

/// Pair `n` at a gap and a share, on a way that is another for each pair.
fn pair(known: &[Known], n: usize, gap: f64, share: f64) -> [Shown<'_>; 2] {
    let way = n as f64 * 0.7;
    let bonds = ties()[n % 4];
    [0, 1].map(|side| {
        let id = (n * 2 + side) as u32;
        let along = if side == 0 { 0.0 } else { gap };
        Shown {
            id,
            who: &known[n * 2 + side],
            stance: Stance::at(0, [Action::Talk, Action::Listen][(n + side) % 2]),
            at: [5.0 + along * way.cos(), 0.2, 7.0 + along * way.sin()],
            // as the simulation turns them: toward each other, by eighths
            turn: ((f64::from(90 + 180 * side as i32) - way.to_degrees()) / 45.0).round() * 45.0,
            passed: 0.0,
            clock: 1.0 + n as f64 * 0.9,
            hauls: false,
            with: Some(With { id: id ^ 1, bond: bonds[side], share, met: false }),
            on: None,
        }
    })
}

/// The pose of one of two and where it goes.
fn stood(two: &[Shown; 2], side: usize, change: impl FnOnce(&mut Spec)) -> (Pose, Place) {
    let (one, other) = (&two[side], &two[1 - side]);
    let mut spec = Spec::new(one, Some(other), GRAIN);
    change(&mut spec);
    let offset = spec.offset;
    let pose = pose::build(spec);
    let place = place(one, Some(other), &pose, offset);
    (pose, place)
}

fn flat(a: [f64; 3], b: [f64; 3]) -> f64 {
    (a[0] - b[0]).hypot(a[2] - b[2])
}

#[test]
fn two_who_talk_stand_where_they_stand_alone() {
    let known = folk_of();
    let (mut paired, mut most, mut widest) = (0, 0.0_f64, 0.0_f64);
    for n in 0..12 {
        for gap in GAPS {
            let two = pair(&known, n, gap, 1.0);
            for (side, one) in two.iter().enumerate() {
                let (pose, place) = stood(&two, side, |_| ());
                paired += usize::from(pose.paired);
                // the same moment of the same person before they have turned at all
                let (alone, _) = stood(&two, side, |spec| if let Some(pair) = &mut spec.pair { pair.share = 0 });
                let feet = pose.tread.map(|(p, _)| Pose::put(p, place.at, place.turn));
                let [x, z] = alone.at;
                let lone = alone.tread.map(|(p, _)| Pose::put([p[0] - x / TALL, p[1], p[2] - z / TALL], one.at, place.turn));
                let mid = |feet: [[f64; 3]; 2]| std::array::from_fn(|a| (feet[0][a] + feet[1][a]) / 2.0);
                most = most.max(flat(mid(feet), mid(lone)));
                let off = flat(feet[0], lone[0]).max(flat(feet[1], lone[1]));
                // who is hostile sets the feet wider, each to its side
                if one.with.unwrap().bond.hostility > 0.0 {
                    widest = widest.max(off);
                } else {
                    assert!(off < 0.02, "a foot of pair {n} at {gap} m is {off} m off");
                }
            }
        }
    }
    println!("{paired} of 96 poses are of two together; the middle of the feet moved {most:.4} m, a hostile foot {widest:.3} m");
    assert!(paired >= 72);
    assert!(most < 0.02 && widest < 0.1, "{most} {widest}");
}

/// Cells of space of two centimetres that a person's surface goes through, and the part there.
fn cells(world: &solid::World, id: u32) -> HashMap<[i32; 3], &str> {
    const CELL: f64 = 0.02;
    let lump = world.lumps.iter().find(|l| l.thing == id as i32).expect("in the world");
    let mut out = HashMap::new();
    for t in lump.t0..lump.t1 {
        let [a, b, c]: [[f64; 3]; 3] = std::array::from_fn(|k| std::array::from_fn(|i| f64::from(world.v[world.i[t * 3 + k] as usize * 8 + i])));
        let long = [(a, b), (b, c), (c, a)].into_iter().flat_map(|(p, q)| (0..3).map(move |i| (p[i] - q[i]).abs())).fold(0.0, f64::max);
        let m = (long / (CELL * 0.7)).ceil().max(1.0) as usize;
        for i in 0..=m {
            for j in 0..=m - i {
                let (u, v) = (i as f64 / m as f64, j as f64 / m as f64);
                let cell = std::array::from_fn(|k| ((a[k] + (b[k] - a[k]) * u + (c[k] - a[k]) * v) / CELL).floor() as i32);
                out.insert(cell, world.part_tag[usize::from(world.tp[t])].as_str());
            }
        }
    }
    out
}

/// At every step of the loop: nothing of one is where something of the other is, but the hands of friends who touch.
#[test]
fn two_who_talk_do_not_go_into_each_other() {
    let known = folk_of();
    let mut alone = 0;
    let mut met: std::collections::BTreeMap<(usize, String), usize> = Default::default();
    for n in 0..12 {
        for gap in [0.8, 0.9, 1.0, 1.1, 1.2, 1.7, 2.2] {
            for beat in 0..8 {
                let mut two = pair(&known, n, gap, 1.0);
                two.iter_mut().for_each(|one| one.clock += f64::from(beat) * 1.6);
                // who has no room for it stands as alone
                if !stood(&two, 0, |_| ()).0.paired {
                    alone += 1;
                    continue;
                }
                let world = Crowd::new().folk(&two, usize::MAX).world;
                let (a, b) = (cells(&world, two[0].id), cells(&world, two[1].id));
                for (cell, part) in &a {
                    if let Some(other) = b.get(cell) {
                        *met.entry((n, format!("{part} at {other}, {gap} m, beat {beat}"))).or_default() += 1;
                    }
                }
            }
        }
    }
    println!("{alone} of 672 moments with no room; met: {met:#?}");
    // a cell or two are shared by what only comes near
    let bad: Vec<_> = met.iter().filter(|((n, what), cells)| **cells > 3 && !(n % 4 == 0 && what.contains("hand"))).collect();
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
fn turning_to_each_other_goes_without_a_jump() {
    let known = folk_of();
    let mut most = (0.0, 0, 0.0, 0);
    let mut first = 0.0_f64;
    for n in 0..12 {
        for gap in GAPS {
            for side in 0..2 {
                let mut before: Option<([f64; 3], f64)> = None;
                for step in 0..=32 {
                    let two = pair(&known, n, gap, f64::from(step) / 32.0);
                    let (pose, place) = stood(&two, side, |_| ());
                    let head = pose.anchors(0, place.at, place.turn).head;
                    if let Some((was, turn)) = before {
                        let far = (0..3).map(|i| (head[i] - was[i]).powi(2)).sum::<f64>().sqrt();
                        // friends so near may touch, and go over to the time of the first
                        if step == 1 && gap < 1.1 && n % 4 == 0 {
                            first = first.max(far);
                        } else if far > most.0 {
                            most = (far, n, gap, step);
                        }
                        let turned = (place.turn - turn).abs();
                        assert!(turned < 180.0 / 32.0 + 1e-6, "pair {n} turned by {turned} degrees at once");
                    }
                    before = Some((head, place.turn));
                }
            }
        }
    }
    println!("the head moved at most {:.4} m in a step (pair {}, {} m, step {}); to the time of the first {first:.3} m", most.0, most.1, most.2, most.3);
    assert!(most.0 < 0.04, "{most:?}");
}

#[test]
fn a_pose_that_stands_in_is_where_its_person_is() {
    let known = folk_of();
    let mut crowd = Crowd::new();
    // one pose of a third person is all there is to stand in
    let third = Shown { id: 90, with: None, at: [0.0; 3], ..pair(&known, 5, 1.2, 1.0)[0] };
    crowd.folk(std::slice::from_ref(&third), usize::MAX);
    let two = pair(&known, 0, 1.2, 1.0);
    crowd.folk(&two, 0);
    for one in &two {
        let stand = &crowd.last[&one.id];
        assert!(!stand.pose.paired);
        assert_eq!((stand.place.at, stand.place.turn), (one.at, one.turn));
    }
    // and a pose of the two still shown when they have parted stays too
    crowd.folk(&two, usize::MAX);
    let parted = two.map(|one| Shown { with: None, stance: Stance::at(0, Action::Hammer), ..one });
    crowd.folk(&parted, 0);
    for one in &parted {
        let stand = &crowd.last[&one.id];
        assert!(stand.pose.paired);
        let [x, _, z] = Pose::turned([stand.pose.at[0], 0.0, stand.pose.at[1]], stand.place.turn);
        assert!(flat([stand.place.at[0] + x, 0.0, stand.place.at[2] + z], one.at) < 1e-9);
        assert_eq!(stand.place.turn, one.turn);
    }
}

#[test]
fn a_talk_takes_one_loop_of_poses_of_each_and_the_same_call_gives_the_same_key() {
    let known = folk_of();
    for (n, gap) in [(0, 0.8), (1, 1.2), (3, 1.7)] {
        let mut keys = [(); 2].map(|()| std::collections::HashSet::new());
        for step in 0..2000 {
            let mut two = pair(&known, n, gap, 1.0);
            two.iter_mut().for_each(|one| one.clock = f64::from(step) / 60.0);
            for (side, keys) in keys.iter_mut().enumerate() {
                let key = || Spec::new(&two[side], Some(&two[1 - side]), GRAIN).key();
                assert!(key() == key());
                keys.insert(key());
            }
        }
        // each of two who keep their own time has the beats of their own cycle
        let two = pair(&known, n, gap, 1.0);
        let looped = [0, 1].map(|side| usize::from(Spec::new(&two[side], Some(&two[1 - side]), GRAIN).steps().expect("a talk goes round")));
        assert_eq!(keys.map(|k| k.len()), looped, "pair {n}");
    }
    let shares: std::collections::HashSet<_> = (0..=32).map(|share| {
        let two = pair(&known, 1, 1.2, f64::from(share) / 32.0);
        Spec::new(&two[0], Some(&two[1]), GRAIN).key()
    }).collect();
    assert_eq!(shares.len(), 8, "alone, six parts of the way, and together");
}

/// Twelve seconds of a talk, with the turning to each other and back, beside the same time without it.
#[test]
fn a_talk_costs_no_more_than_the_poses_of_two_more_loops() {
    let known = folk_of();
    let made = |together: bool| {
        let (mut crowd, before) = (Crowd::new(), pose::MADE.with(std::cell::Cell::get));
        for frame in 0..60 * 14 {
            let share = f64::from((frame - 60).clamp(0, 32).min(60 * 13 - frame).max(0)) / 32.0;
            let mut two = pair(&known, 1, 1.2, share);
            for one in &mut two {
                one.clock = f64::from(frame) / 60.0;
                one.with = one.with.filter(|_| together && share > 0.0);
            }
            crowd.folk(&two, usize::MAX);
        }
        pose::MADE.with(std::cell::Cell::get) - before
    };
    let (alone, together) = (made(false), made(true));
    println!("two who talk: {together} poses, alone {alone}");
    // of each: one loop, and on each of the two ways of turning the parts of the way and the steps gone by meanwhile
    let two = pair(&known, 1, 1.2, 1.0);
    let looped: u64 = [0, 1].map(|side| u64::from(Spec::new(&two[side], Some(&two[1 - side]), GRAIN).steps().expect("a talk goes round"))).iter().sum();
    assert!(together <= alone + looped + 4 * 12, "{together} against {alone}");
}

#[test]
fn a_pose_of_one_who_is_met_is_kept_apart() {
    let known = folk_of();
    let plain = pair(&known, 1, 1.2, 1.0);
    let mut met = pair(&known, 1, 1.2, 1.0);
    met[1].with = met[1].with.map(|with| With { met: true, ..with });
    let turned = |crowd: &mut Crowd, two: &[Shown]| crowd.folk(two, usize::MAX).world.v.clone();
    for [first, then] in [[&plain, &met], [&met, &plain]] {
        let mut crowd = Crowd::new();
        let [a, b] = [turned(&mut crowd, first), turned(&mut crowd, then)];
        assert!(crowd.last[&met[1].id].pose.paired);
        assert!(a != b, "a kept pose of the other kind is shown");
    }
}
