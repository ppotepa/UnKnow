//! Scripted plays of stage 5 without a window: the chronicle every run leaves.

use crate::game::{Game, Target};
use crate::Options;
use chronicle::{Kind, Log};
use kernel::{EventId, PersonId};
use world::items::Item;
use world::{PlaceKind, Pos};

/// The demo's options, with a chronicle written to `log` when given.
fn options(keys: &str, log: Option<String>) -> Options {
    Options {
        seed: 1, scale: 2, tile: 32, frames: 0, palette: 0, shot: None, size: 44, people: 16, warp: 0, mute: true, dev: false,
        keys: keys.to_string(), board: crate::board::DEFAULT_SIZE, at: String::new(), record: None, log, no_log: false,
    }
}

/// A file of this test run in the system's temporary folder.
fn temp(name: &str) -> String {
    std::env::temp_dir().join(format!("uknown-stage5-{}-{name}.log", std::process::id())).to_string_lossy().into_owned()
}

/// The demo town at noon with a chronicle kept in memory.
fn journaled() -> Game {
    crate::session(&options("", None), true)
}

/// Every line of the game's chronicle so far, read back.
fn log_of(g: &Game) -> Log {
    Log::read(&g.journal.lines_from(0).join("\n")).expect("a chronicle")
}

/// Presses keys as `--keys` takes them.
fn press(g: &mut Game, keys: &str) {
    crate::feed(g, keys);
}

/// Moves the talk's cursor to the first row whose label passes `wanted` and confirms it.
fn choose(g: &mut Game, wanted: impl Fn(&str) -> bool) {
    let rows = g.menu();
    let i = rows.iter().position(|r| wanted(&r.label)).unwrap_or_else(|| panic!("no such row in {:?}", rows.iter().map(|r| r.label.clone()).collect::<Vec<_>>()));
    for _ in 0..i {
        press(g, "Down");
    }
    press(g, "Z");
}

/// Puts the player on a tile.
fn stand(g: &mut Game, at: Pos) {
    g.x = at.x * g.tile + g.tile / 2;
    g.y = at.y * g.tile + g.tile * 3 / 4;
    g.sim.set_player(at);
}

/// Lets `minutes` of game time pass, a minute a frame.
fn wait(g: &mut Game, minutes: u32) {
    g.pace = 60;
    for _ in 0..minutes {
        g.step();
    }
    g.pace = 1;
}

/// Every event the chain of causes reaches back from `from`, itself included.
fn chain(log: &Log, from: EventId) -> Vec<EventId> {
    let mut seen = vec![from];
    let mut k = 0;
    while k < seen.len() {
        for c in log.causes_of(seen[k]) {
            if !seen.contains(&c) {
                seen.push(c);
            }
        }
        k += 1;
    }
    seen
}

/// The first event of a kind whose text passes `wanted`.
fn find(log: &Log, kind: Kind, wanted: impl Fn(&str) -> bool) -> Option<EventId> {
    log.events().iter().find(|e| e.kind == kind && wanted(&e.text)).map(|e| e.id)
}

/// The keys of a short play: a talk with whoever is in reach at the start, then a walk and a wait.
const SHORT: &str = "Wait:5,Z,Z,Z,Z,Z,X,X,X,Right:30,Down:20,F4,Wait:120,F4";

#[test]
fn a_plain_run_writes_one_file_ending_with_the_state_hash() {
    let path = temp("plain");
    let g = crate::play(&options(SHORT, Some(path.clone())));
    let text = std::fs::read_to_string(&path).expect("the chronicle was written");
    let _ = std::fs::remove_file(&path);
    let last = chronicle::parse(text.lines().last().expect("a line")).expect("the last line parses");
    assert_eq!(last.kind, Kind::End);
    assert!(last.text.starts_with(&format!("hash:{:016x}", g.hash())), "{}", last.text);
    assert!(text.lines().next().is_some_and(|l| l.contains(" RUN seed:1 ")), "{}", &text[..80]);
}

#[test]
fn the_same_keys_give_the_same_file_twice() {
    let (a, b) = (temp("twice-a"), temp("twice-b"));
    crate::play(&options(SHORT, Some(a.clone())));
    crate::play(&options(SHORT, Some(b.clone())));
    let (ta, tb) = (std::fs::read_to_string(&a).unwrap(), std::fs::read_to_string(&b).unwrap());
    let _ = (std::fs::remove_file(&a), std::fs::remove_file(&b));
    assert!(ta.lines().count() > 200, "{}", ta.lines().count());
    assert_eq!(ta, tb);
}

#[test]
fn a_run_without_a_log_is_the_same_run() {
    let a = crate::play(&options(SHORT, None)).hash();
    let path = temp("same");
    let b = crate::play(&options(SHORT, Some(path.clone()))).hash();
    let _ = std::fs::remove_file(&path);
    assert_eq!(a, b);
}

/// A longer play by keys: a talk, a purchase in the store, blows at the boar, a night.
fn demo() -> Game {
    let mut g = journaled();
    press(&mut g, "Wait:5");
    // A talk with whoever stands in reach.
    let who = (0..g.player.0).map(PersonId).find(|&p| g.with_player(p)).expect("someone outdoors");
    (g.x, g.y) = g.feet(who);
    press(&mut g, "Z,Z,Z,Z,Z,X,X,X");
    // A purchase from the store's keeper.
    g.place_player("store");
    press(&mut g, "Z,Down,Z");
    if g.conv.is_some() {
        choose(&mut g, |l| l.starts_with("buy "));
        choose(&mut g, |l| l.starts_with("pay "));
        press(&mut g, "X,X,X");
    }
    // Blows at the boar with a spear.
    let me = g.player.index();
    g.soc.goods[me].add(Item::Spear, 1);
    g.soc.goods[me].wielded = Some(Item::Spear);
    for _ in 0..8 {
        let boar = g.beasts[0];
        if !boar.alive || g.room.is_some() {
            break;
        }
        stand(&mut g, boar.at);
        press(&mut g, "Z,Z");
        g.soc.health[me] = g.soc.health[me].max(60);
    }
    wait(&mut g, 18 * 60);
    g
}

#[test]
fn every_event_that_is_not_a_root_has_an_earlier_cause() {
    let mut g = demo();
    g.jot_end();
    let lines = g.journal.lines_from(0).to_vec();
    assert!(lines.len() > 500, "{}", lines.len());
    for (n, line) in lines.iter().enumerate() {
        let e = chronicle::parse(line).unwrap_or_else(|| panic!("does not parse: {line}"));
        assert_eq!(&chronicle::spell(&e), line);
        assert_eq!(e.id.0 as usize, n, "{line}");
        assert!(e.kind.may_be_root() || e.causes[0].is_some(), "no cause: {line}");
        assert!(e.causes.iter().flatten().all(|c| c.0 < e.id.0), "a later cause: {line}");
    }
    let faults = Log::read(&lines.join("\n")).unwrap().check();
    assert!(faults.is_empty(), "{:?}", faults.iter().take(5).map(|f| &f.message).collect::<Vec<_>>());
    // The play left its marks.
    for kind in [Kind::Key, Kind::Move, Kind::Sit, Kind::Op, Kind::Deed, Kind::Learnt, Kind::Board, Kind::Read, Kind::World, Kind::Go, Kind::Snap] {
        assert!(lines.iter().any(|l| l.split(' ').nth(4) == Some(kind.word())), "no {}", kind.word());
    }
}

#[test]
fn a_lie_found_out_leads_back_to_the_telling_and_to_what_was_seen() {
    let mut g = journaled();
    let world = g.sim.world();
    let hand = (0..g.player.0).map(PersonId).find(|&p| world.place(world.person(p).work).kind == PlaceKind::Farm && g.with_player(p)).expect("a farm hand outdoors");
    (g.x, g.y) = g.feet(hand);
    assert_eq!(g.target(), Some(Target::Person(hand)));
    press(&mut g, "Z,Z");
    choose(&mut g, |l| l == "Tell");
    choose(&mut g, |l| l == "tell");
    // The boast is the only topic when the player knows nothing yet, and is then taken at once.
    if g.menu().iter().any(|r| r.label == "I killed the boar") {
        choose(&mut g, |l| l == "I killed the boar");
    }
    choose(&mut g, |l| l == "plain");
    let log = log_of(&g);
    let name = g.journal.name(hand);
    let fall = find(&log, Kind::Op, |t| t.starts_with(&format!("REL {name} you trust -"))).expect("trust in the player falls");
    let reached = chain(&log, fall);
    let told = find(&log, Kind::Move, |t| t.starts_with(&format!("you {name} tell plain kill(agent:you patient:boar"))).expect("the telling");
    let seen = find(&log, Kind::Learnt, |t| t.starts_with(&format!("{name} ruin(agent:boar ")) && t.ends_with("saw-the-fields")).expect("the sighting");
    assert!(reached.contains(&told), "{reached:?}");
    assert!(reached.contains(&seen), "{reached:?}");
    assert!(find(&log, Kind::Refuted, |t| t.starts_with(&name) && t.contains("liar:you")).is_some());
}

#[test]
fn the_kill_carried_past_onlookers_is_on_the_next_board_back_to_the_deed() {
    let mut g = journaled();
    let me = g.player.index();
    g.soc.goods[me].add(Item::Spear, 1);
    g.soc.goods[me].wielded = Some(Item::Spear);
    for _ in 0..60 {
        if !g.beasts[0].alive {
            break;
        }
        let at = g.beasts[0].at;
        stand(&mut g, at);
        assert_eq!(g.target(), Some(Target::Beast(0)));
        press(&mut g, "Z,Z");
        g.soc.health[me] = g.soc.health[me].max(80);
    }
    assert!(!g.beasts[0].alive, "the boar never fell");
    // Home past two people.
    let near: Vec<PersonId> = (0..g.player.0).map(PersonId).filter(|&p| g.sim.bodies()[p.index()].inside.is_none() && !g.sim.world().in_wild(g.tile_of(p))).take(2).collect();
    for p in near {
        let at = g.tile_of(p);
        stand(&mut g, at);
        g.step();
    }
    wait(&mut g, 24 * 60);
    let log = log_of(&g);
    let deed = find(&log, Kind::Deed, |t| t.starts_with("kill(agent:you patient:boar")).expect("the kill");
    assert!(log.events().iter().filter(|e| e.kind == Kind::Seen && log.causes_of(e.id).contains(&deed)).count() >= 2);
    let entry = find(&log, Kind::Board, |t| t.contains("about:kill(agent:you patient:boar")).expect("the kill on the board");
    assert!(chain(&log, entry).contains(&deed));
}

#[test]
fn a_snapshot_every_morning_holds_the_stores_and_mood_of_the_simulation() {
    let mut g = journaled();
    let mut mornings = 0;
    g.pace = 60;
    for _ in 0..3 * 24 * 60 {
        let day = g.board.day;
        g.step();
        if g.board.day == day {
            continue;
        }
        mornings += 1;
        let snap = g.journal.snap.expect("a snapshot this morning");
        let line = &g.journal.lines_from(snap.0 as usize)[0];
        let m = g.sim.mood();
        let p = crate::journal::pct;
        assert!(line.contains(&format!(" SNAP mood:{}/{}/{} ", p(m.anxiety), p(m.irritability), p(m.suspicion))), "{line}");
        assert!(line.contains(&format!(" stores:{} ", g.sim.stores())), "{line}");
        assert!(line.contains(&format!("d{} 06:", g.sim.now().day())), "{line}");
    }
    assert_eq!(mornings, 3);
}
