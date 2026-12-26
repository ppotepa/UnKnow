use super::pose::Pose;
use super::*;
use super::On;
use crate::figure::Moment;
use art::people::{Action, Person, ACTIONS};

const PEOPLE: u64 = 12;

fn folk_of() -> Vec<Known> {
    (0..PEOPLE).map(|i| Known::new(&Person::from_seed(i * 7 + 1), i)).collect()
}

fn stance(action: Action) -> Stance {
    Stance::at(0, action)
}

fn shown<'a>(id: u32, who: &'a Known, action: Action) -> Shown<'a> {
    Shown { id, who, stance: stance(action), at: [f64::from(id) * 2.0, 0.0, 0.0], turn: 30.0, passed: 0.0, clock: 0.7, hauls: false, with: None, on: None }
}

/// Every stance: each action, a load, a passing, and two together.
fn stances(known: &[Known]) -> Vec<Vec<Shown<'_>>> {
    let all = |f: &dyn Fn(u32, &mut Shown)| -> Vec<Shown<'_>> {
        known.iter().enumerate().map(|(i, who)| {
            let mut one = shown(i as u32, who, Action::Idle);
            f(i as u32, &mut one);
            one
        }).collect()
    };
    let mut out: Vec<Vec<Shown>> = ACTIONS.iter().map(|&a| all(&|_, one| one.stance = stance(a))).collect();
    out.push(all(&|_, one| one.hauls = true));
    out.push(all(&|_, one| one.stance.from = Some((Moment { action: Action::Walk, picture: 0 }, 5))));
    for action in [Action::Talk, Action::Walk] {
        out.push(all(&|i, one| {
            one.stance = stance(action);
            let bond = Bond { familiarity: 60.0, liking: 40.0, ..Bond::default() };
            one.with = Some(With { id: i ^ 1, bond, share: 1.0, met: false });
        }));
    }
    out
}

fn lying(action: Action) -> bool {
    matches!(action, Action::Sleep | Action::Death)
}

/// The corners of one person of a world.
fn corners(world: &solid::World, id: u32) -> impl Iterator<Item = [f64; 3]> + '_ {
    let lump = world.lumps.iter().find(|l| l.thing == id as i32).expect("everyone is in the world");
    (lump.v0..lump.v1).map(|n| [0, 1, 2].map(|a| f64::from(world.v[n * 8 + a])))
}

#[test]
fn every_stance_is_the_librarys_mesh_on_the_floor() {
    let known = folk_of();
    let (mut lowest, mut striding) = (0.0_f64, 0.0_f64);
    for people in stances(&known) {
        let mut crowd = Crowd::new();
        let folk = crowd.folk(&people, usize::MAX);
        assert_eq!(folk.anchors.len(), people.len());
        for (one, anchors) in people.iter().zip(&folk.anchors) {
            let lump = folk.world.lumps.iter().find(|l| l.thing == one.id as i32).unwrap();
            let (scene, _) = crowd.last[&one.id].pose.spec.scene();
            assert_eq!(lump.t1 - lump.t0, scene.triangles.len());
            let low = corners(&folk.world, one.id).map(|p| p[1]).fold(f64::MAX, f64::min);
            assert_eq!(anchors.id, one.id);
            for a in 0..3 {
                assert!(anchors.head[a] >= lump.lo[a] - 0.02 && anchors.head[a] <= lump.hi[a] + 0.02, "head outside: {:?}", one.stance.now.action);
            }
            assert!(anchors.top >= anchors.head[1]);
            if !lying(one.stance.now.action) {
                if crowd.last[&one.id].pose.spec.strides() {
                    striding = striding.min(low);
                } else {
                    // what is dug out of the ground lies in it
                    let of_body = |p: usize| folk.world.part_tag[p] != "earth";
                    let low = (lump.t0..lump.t1)
                        .filter(|&t| of_body(usize::from(folk.world.tp[t])))
                        .flat_map(|t| (0..3).map(move |c| t * 3 + c))
                        .map(|c| f64::from(folk.world.v[folk.world.i[c] as usize * 8 + 1]))
                        .fold(f64::MAX, f64::min);
                    lowest = lowest.min(low);
                    assert!(low > -0.01, "under the floor by {low}: {:?} of {}", one.stance.now.action, one.id);
                }
                assert!(anchors.head[1] > anchors.chest[1], "{:?} of {}: head {} chest {}", one.stance.now.action, one.id, anchors.head[1], anchors.chest[1]);
            }
        }
    }
    println!("lowest corner: {lowest:.4} m standing, {striding:.4} m walking or running");
}

#[test]
fn the_same_people_give_the_same_world_and_nobody_is_missing() {
    let known = folk_of();
    let people: Vec<Shown> = known.iter().enumerate().map(|(i, who)| shown(i as u32, who, Action::Talk)).collect();
    let (a, b) = (Crowd::new().folk(&people, usize::MAX), Crowd::new().folk(&people, usize::MAX));
    assert_eq!((&a.world.v, &a.world.i, &a.world.tm, &a.world.tp), (&b.world.v, &b.world.i, &b.world.tm, &b.world.tp));
    assert_eq!(a.anchors, b.anchors);
    let mut crowd = Crowd::new();
    assert_eq!(crowd.folk(&people, 0).world.lumps.len(), people.len(), "the first call with no budget");
    let later: Vec<Shown> = people.iter().map(|p| Shown { clock: p.clock + 0.9, stance: stance(Action::Hammer), ..shown(p.id, p.who, Action::Hammer) }).collect();
    let before = crowd.poses.len();
    assert_eq!(crowd.folk(&later, 0).world.lumps.len(), people.len());
    assert_eq!(crowd.poses.len(), before, "nothing new is built without a budget");
    assert_eq!(crowd.folk(&later, 3).world.lumps.len(), people.len());
    assert_eq!(crowd.poses.len(), before + 3);
}

#[test]
fn no_more_poses_are_kept_than_asked_for() {
    let known = folk_of();
    let people: Vec<Shown> = known.iter().enumerate().map(|(i, who)| shown(i as u32, who, Action::Idle)).collect();
    let mut crowd = Crowd::new();
    crowd.kept = 5;
    assert_eq!(crowd.folk(&people, usize::MAX).world.lumps.len(), people.len());
    assert_eq!(crowd.poses.len(), 5);
}

#[test]
fn a_foot_that_carries_the_weight_stays_where_it_stands() {
    let known = folk_of();
    for (i, who) in known.iter().enumerate().take(6) {
        for (action, hauls) in [(Action::Walk, false), (Action::Run, false), (Action::Walk, true)] {
            let mut crowd = Crowd::new();
            let (mut before, mut most, mut down) = (None::<[([f64; 3], bool); 2]>, 0.0_f64, 0);
            for step in 0..=200 {
                let passed = f64::from(step) * 0.05;
                let turn = 40.0_f64;
                let (s, c) = turn.to_radians().sin_cos();
                let one = Shown { passed, turn, hauls, at: [s * passed, 0.0, c * passed], ..shown(i as u32, who, action) };
                let spec = pose::Spec::new(&one, None, GRAIN);
                let offset = spec.offset;
                crowd.folk(std::slice::from_ref(&one), usize::MAX);
                let pose = &crowd.last[&one.id].pose;
                let at = [one.at[0] + s * offset, 0.0, one.at[2] + c * offset];
                let now = pose.tread.map(|(p, down)| (Pose::put(p, at, turn), down));
                for side in 0..2 {
                    if let Some(before) = before.filter(|b| b[side].1 && now[side].1) {
                        let (a, b) = (before[side].0, now[side].0);
                        most = most.max((a[0] - b[0]).hypot(a[2] - b[2]));
                        down += 1;
                    }
                }
                before = Some(now);
            }
            assert!(down > 40, "{action:?}: a foot was down in two steps only {down} times");
            assert!(most < 0.015, "{action:?} of {i}, load {hauls}: a standing foot moved {most} m");
        }
    }
}

#[test]
fn skin_and_faces_come_over() {
    let known = folk_of();
    let folk = Crowd::new().folk(&[shown(0, &known[0], Action::Idle)], usize::MAX);
    let world = &folk.world;
    assert!(world.mats.iter().any(|m| m.kind == solid::Stuff::Skin));
    assert!(world.part_tag.iter().any(|p| p == "head"));
    // a drawing gives the same answer on a thread that did not build the pose
    let mats = world.mats.clone();
    let sample = |mats: &[solid::Material]| -> Vec<(usize, u64)> {
        mats.iter().filter_map(|m| m.tex.as_ref()).flat_map(|tex| {
            (0..40).map(|k| {
                let mut hit = solid::Hit { m: 0, l: 0.0, px: 0.01, x: 0.0, y: 0.0, z: 0.0 };
                tex(f64::from(k) * 9.0 - 180.0, f64::from(k) / 40.0, &mut hit);
                (hit.m, hit.l.to_bits())
            }).collect::<Vec<_>>()
        }).collect()
    };
    let here = sample(&mats);
    assert!(!here.is_empty());
    assert_eq!(std::thread::spawn(move || sample(&mats)).join().unwrap(), here);
}

#[test]
fn one_who_sits_has_the_seat_under_them_and_the_feet_on_the_floor() {
    let known = folk_of();
    for (top, table, eats) in [(0.45, None, false), (0.46, Some(0.77), false), (0.43, Some(0.77), true)] {
        for action in [Action::Idle, Action::Talk, Action::Listen] {
            let people: Vec<Shown> = known.iter().enumerate().map(|(i, who)| Shown { at: [0.0; 3], turn: 0.0, on: Some(On::Seat { top, table, eats }), ..shown(i as u32, who, action) }).collect();
            let folk = Crowd::new().folk(&people, usize::MAX);
            for (one, anchors) in people.iter().zip(&folk.anchors) {
                let low = corners(&folk.world, one.id).map(|p| p[1]).fold(f64::MAX, f64::min);
                // the legs of a child may hang over the edge of the seat
                let child = Person::from_seed(u64::from(one.id) * 7 + 1).age == art::people::Age::Child;
                assert!((-0.01..if child { 0.08 } else { 0.01 }).contains(&low), "the feet of {} are at {low}, a child: {child}", one.id);
                let seat = corners(&folk.world, one.id).filter(|p| p[0].abs() < 0.14 && p[2].abs() < 0.14 && p[1] > top - 0.2).map(|p| p[1]).fold(f64::MAX, f64::min);
                assert!((seat - top).abs() < 0.02, "{} of {action:?} sits at {seat}, the seat is at {top}", one.id);
                assert!(anchors.head[1] > anchors.chest[1] && anchors.chest[1] > top);
            }
        }
    }
}

#[test]
fn a_sleeper_lies_on_the_bed_with_the_head_on_the_pillow() {
    let known = folk_of();
    let (top, pillow) = (0.555, 0.66);
    let people: Vec<Shown> = known.iter().enumerate().map(|(i, who)| Shown { at: [0.0; 3], turn: 0.0, on: Some(On::Bed { top, pillow }), ..shown(i as u32, who, Action::Sleep) }).collect();
    let folk = Crowd::new().folk(&people, usize::MAX);
    for (one, anchors) in people.iter().zip(&folk.anchors) {
        let low = corners(&folk.world, one.id).map(|p| p[1]).fold(f64::MAX, f64::min);
        assert!((low - top).abs() < 0.02, "{} lies at {low}", one.id);
        assert!(anchors.head[0].hypot(anchors.head[2]) < 0.12, "the head of {} is at {:?}", one.id, anchors.head);
        assert!(anchors.head[1] > pillow, "the head of {} is in the pillow: {}", one.id, anchors.head[1]);
        let to = corners(&folk.world, one.id).map(|p| p[2]).fold(f64::MIN, f64::max);
        assert!(to < 1.6, "{} hangs over the foot of the bed: {to}", one.id);
        // the body from the shoulders down is on the mattress over its whole length
        let mut z = 0.4;
        while z + 0.2 < to {
            let low = corners(&folk.world, one.id).filter(|p| p[2] >= z && p[2] < z + 0.2).map(|p| p[1]).fold(f64::MAX, f64::min);
            assert!(low < top + 0.03, "{} is over the bed by {} at {z}", one.id, low - top);
            z += 0.2;
        }
    }
}

/// What every drawing of some materials gives at points all over its sheet.
fn drawn(mats: &[solid::Material]) -> Vec<(usize, u64)> {
    let mut out = Vec::new();
    for tex in mats.iter().filter_map(|m| m.tex.as_ref()) {
        for k in 0..24 {
            for n in 0..24 {
                let mut hit = solid::Hit { m: 0, l: 0.0, px: 0.004, x: 0.0, y: 0.0, z: 0.0 };
                tex(f64::from(k) * 15.0 - 180.0, f64::from(n) / 23.0, &mut hit);
                out.push((hit.m, hit.l.to_bits()));
            }
        }
    }
    out
}

#[test]
fn drawings_built_again_on_a_coarse_mesh_are_the_same() {
    let known: Vec<Known> = (0..40).map(|i| Known::new(&Person::from_seed(i * 13 + 2), i)).collect();
    for action in [Action::Idle, Action::Sew, Action::Sleep, Action::Attack] {
        let people: Vec<Shown> = known.iter().enumerate().map(|(i, who)| shown(i as u32, who, action)).collect();
        // the thread that built the poses has the drawings of the fine mesh
        let mats = Crowd::new().folk(&people, usize::MAX).world.mats.clone();
        let here = drawn(&mats);
        assert!(std::thread::spawn(move || drawn(&mats)).join().unwrap() == here, "{action:?}");
    }
}

#[test]
fn a_loop_has_the_poses_of_its_beats_and_a_passing_its_sixteenths() {
    let known = folk_of();
    for action in [Action::Idle, Action::Talk, Action::Hammer] {
        let mut keys = std::collections::HashSet::new();
        for step in 0..2000 {
            let one = Shown { clock: f64::from(step) / 60.0, ..shown(0, &known[0], action) };
            keys.insert(pose::Spec::new(&one, None, GRAIN).key());
        }
        let poses = pose::Spec::new(&shown(0, &known[0], action), None, GRAIN).steps().expect("it goes round");
        assert_eq!(keys.len(), usize::from(poses), "{action:?}");
    }
    let shares: std::collections::HashSet<_> = (0..16)
        .map(|share| {
            let mut one = shown(0, &known[0], Action::Idle);
            one.stance.from = Some((Moment { action: Action::Walk, picture: 0 }, share));
            pose::Spec::new(&one, None, GRAIN).key()
        })
        .collect();
    assert_eq!(shares.len(), 16);
}

#[test]
fn only_what_reaches_the_figure_marks_a_person() {
    let who = Person::from_seed(8);
    let mark = |who: &Person| Known::new(who, 3).mark;
    let mut other = who;
    other.marks.dirt = other.marks.dirt.wrapping_add(1);
    assert_eq!(mark(&who), mark(&other), "dirt is not drawn on the figure");
    other.carrying = !who.carrying;
    assert_ne!(mark(&who), mark(&other));
}

/// One who waits for every pose, and for whom nobody is far.
const WAITS: Watch = Watch { player: 3, far: 1e9, complete: true, own_eyes: false };

/// Thirty people, two metres apart.
fn thirty() -> Vec<Known> {
    (0..30).map(|i| Known::new(&Person::from_seed(i * 7 + 1), i)).collect()
}

fn standing(known: &[Known], action: Action) -> Vec<Shown<'_>> {
    known.iter().enumerate().map(|(i, who)| shown(i as u32, who, action)).collect()
}

/// The same people at another time: who looks is shown a change only on another beat.
fn at_time(people: Vec<Shown<'_>>, clock: f64) -> Vec<Shown<'_>> {
    people.into_iter().map(|one| Shown { clock, ..one }).collect()
}

fn made_here() -> u64 {
    pose::MADE.with(std::cell::Cell::get)
}

#[test]
fn the_far_are_coarse() {
    let known = folk_of();
    let people = standing(&known, Action::Idle);
    // they stand 2 m apart along x: beyond 5 m of the player are the last ones
    let near = Crowd::new().folk_for(&people, &WAITS).world;
    let far = Crowd::new().folk_for(&people, &Watch { far: 5.0, ..WAITS }).world;
    for (a, b) in near.lumps.iter().zip(&far.lumps) {
        let coarse = (a.thing - 3).abs() * 2 > 5;
        assert_eq!(b.t1 - b.t0 < a.t1 - a.t0, coarse, "{}", a.thing);
    }
}

#[test]
fn waited_for_the_worker_gives_what_the_calling_thread_builds() {
    let known = folk_of();
    for people in stances(&known) {
        let here = Crowd::new().folk(&people, usize::MAX);
        let before = made_here();
        let apart = Crowd::new().folk_for(&people, &WAITS);
        assert_eq!(made_here(), before, "a pose was built on the calling thread");
        let (a, b) = (&here.world, &apart.world);
        assert_eq!((&a.v, &a.i, &a.tm, &a.tp, &a.part_tag), (&b.v, &b.i, &b.tm, &b.tp, &b.part_tag), "{:?}", people[0].stance.now.action);
        assert_eq!(here.anchors, apart.anchors);
    }
}

#[test]
fn a_crowd_that_appears_at_once_is_built_aside_and_settles() {
    let known = thirty();
    let people = standing(&known, Action::Idle);
    let watch = Watch { complete: false, ..WAITS };
    let mut crowd = Crowd::new();
    let before = made_here();
    let settled = (0..2000).find_map(|frame| {
        let folk = crowd.folk_for(&people, &watch);
        assert_eq!(folk.world.lumps.len(), people.len(), "nobody is missing in frame {frame}");
        let all = people.iter().all(|one| crowd.last[&one.id].pose.spec.key() == pose::Spec::new(one, None, GRAIN).key());
        std::thread::sleep(std::time::Duration::from_millis(5));
        all.then_some(folk.world)
    });
    let settled = settled.expect("everybody is themselves within 2000 frames");
    assert_eq!(made_here(), before, "a pose was built on the calling thread");
    let fresh = Crowd::new().folk(&people, usize::MAX).world;
    assert_eq!((&settled.v, &settled.i, &settled.tm, &settled.tp, &settled.part_tag), (&fresh.v, &fresh.i, &fresh.tm, &fresh.tp, &fresh.part_tag));
}

#[test]
fn no_pose_is_queued_twice_and_the_newest_wishes_come_first() {
    let known = thirty();
    let watch = Watch { complete: false, ..WAITS };
    let mut crowd = Crowd::new();
    // one pose kept, so that there is something to stand in, and the worker idle
    crowd.folk_for(&standing(&known[..1], Action::Sleep), &WAITS);
    crowd.worker.as_ref().unwrap().hold(true);
    let keys = |people: &[Shown]| -> Vec<pose::Key> { people.iter().map(|one| pose::Spec::new(one, None, GRAIN).key()).collect() };
    let idle = at_time(standing(&known, Action::Idle), 1.7);
    for _ in 0..3 {
        assert_eq!(crowd.folk_for(&idle, &watch).world.lumps.len(), idle.len());
    }
    let queued = crowd.worker.as_ref().unwrap().queued();
    assert_eq!(queued.len(), idle.len());
    assert!(keys(&idle).iter().all(|key| queued.iter().filter(|k| *k == key).count() == 1));
    assert!(queued[0] == keys(&idle)[3], "the player is first");
    let hammer = at_time(standing(&known[..5], Action::Hammer), 2.7);
    crowd.folk_for(&hammer, &watch);
    let queued = crowd.worker.as_ref().unwrap().queued();
    assert_eq!(queued.len(), idle.len() + hammer.len());
    assert!(queued[0] == keys(&hammer)[3], "the player is first");
    assert!(keys(&hammer).iter().all(|key| queued[..hammer.len()].contains(key)), "the newest wishes are first");
}

#[test]
fn a_dropped_crowd_ends_its_thread() {
    let (tell, told) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let known = thirty();
        let mut crowd = Crowd::new();
        crowd.folk_for(&standing(&known, Action::Idle), &Watch { complete: false, ..WAITS });
        drop(crowd);
        tell.send(()).unwrap();
    });
    told.recv_timeout(std::time::Duration::from_secs(60)).expect("the drop returns");
}

#[test]
fn who_stands_keeps_their_mesh_and_a_still_crowd_its_world() {
    let known = folk_of();
    let mut people: Vec<Shown> = known.iter().enumerate().map(|(i, who)| shown(i as u32, who, Action::Idle)).collect();
    let mut crowd = Crowd::new();
    let [a, b, c] = [0; 3].map(|_| crowd.folk(&people, usize::MAX).world);
    assert!(Arc::ptr_eq(&b, &c));
    assert_eq!((&a.v, &a.i), (&c.v, &c.i));
    people[2].at[2] += 1.0;
    let moved = crowd.folk(&people, usize::MAX).world;
    let fresh = Crowd::new().folk(&people, usize::MAX).world;
    assert_eq!((&moved.v, &moved.i, &moved.tm, &moved.tp, &moved.part_tag), (&fresh.v, &fresh.i, &fresh.tm, &fresh.tp, &fresh.part_tag));
}

#[test]
fn a_world_is_held_only_while_nobody_changes() {
    let known = folk_of();
    let mut people: Vec<Shown> = known.iter().enumerate().map(|(i, who)| shown(i as u32, who, Action::Idle)).collect();
    let mut crowd = Crowd::new();
    assert_eq!(Arc::strong_count(&crowd.folk(&people, usize::MAX).world), 1, "who gets a new world need not copy it");
    let still = crowd.folk(&people, usize::MAX).world;
    for _ in 0..3 {
        assert!(Arc::ptr_eq(&still, &crowd.folk(&people, usize::MAX).world));
    }
    people[2].at[2] += 1.0;
    let moved = crowd.folk(&people, usize::MAX).world;
    assert_eq!(Arc::strong_count(&moved), 1);
    assert_eq!(Arc::strong_count(&still), 1, "the old world is let go");
}
