//! Scripted plays of stage 5 without a window: the chronicle every run leaves.

use know::fx::FrameForms;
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
        keys: keys.to_string(), board: crate::board::DEFAULT_SIZE, at: String::new(), record: None, log, no_log: false, demo: None, group_conversations: false, scenario: None, no_trial: false, living: None, road: false,
    }
}

/// A file of this test run in the system's temporary folder.
fn temp(name: &str) -> String {
    std::env::temp_dir().join(format!("uknown-stage5-{}-{name}.log", std::process::id())).to_string_lossy().into_owned()
}

/// The demo town at noon with a chronicle kept in memory.
fn journaled() -> Game {
    crate::session_old(&options("", None), true)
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
const SHORT: &str = "Wait:5,Z,Z,Z,Z,Z,X,X,X,D:30,S:20,F4,Wait:120,F4";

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

#[test]
fn warp_resolves_conversations_before_the_next_morning() {
    let mut o = options("", None);
    o.warp = 3 * 24 * 60;
    let mut g = crate::session_old(&o, true);
    g.step();
    let log = log_of(&g);
    let mornings: Vec<_> = log.events().iter()
        .filter(|e| e.kind == Kind::Snap && e.text.starts_with("mood:"))
        .map(|e| (e.at.day(), e.at.hour(), e.at.minute())).collect();
    assert_eq!(mornings, [(60, 6, 0), (61, 6, 0), (62, 6, 0), (63, 6, 0)]);
    let mut talks = 0;
    for e in log.events().iter().filter(|e| e.kind == Kind::Move) {
        let causes: Vec<_> = log.causes_of(e.id).into_iter().map(|id| log.get(id).unwrap()).collect();
        if let Some(talk) = causes.iter().find(|c| c.kind == Kind::World && c.text.starts_with("talk ")) {
            talks += 1;
            assert_eq!(e.at, talk.at, "late telling {e:?}");
            assert!(causes.iter().all(|c| c.at <= talk.at), "future source for {e:?}");
        }
    }
    assert!(talks > 0);
    assert!(!log.events().iter().any(|e| e.kind == Kind::Learnt && e.text.starts_with("you ") && e.at.0 < g.sim.now().0 - 1));
}

#[test]
fn inventory_choice_is_part_of_the_session() {
    let mut a = journaled();
    let mut b = journaled();
    // I opens the things page; the cursor is the side's, in no hash, until a thing is used.
    press(&mut a, "I,Down,Up");
    press(&mut b, "I,Down");
    assert_ne!(a.focus.row, b.focus.row);
    press(&mut a, "Z");
    press(&mut b, "Z");
    assert_ne!(a.hash(), b.hash());
    assert_ne!(a.soc.health[a.player.index()], b.soc.health[b.player.index()]);
}

#[test]
fn a_stalled_audio_device_does_not_block_the_next_input_poll() {
    struct Window(u32);
    impl platform::Window for Window {
        fn poll(&mut self, _: &mut Vec<platform::InputEvent>) { self.0 += 1; }
        fn present(&mut self, _: &platform::Frame) {}
    }
    struct Clock;
    impl platform::Clock for Clock {
        fn micros(&self)->u64 {0}
        fn sleep(&self,_:u64){}
    }
    struct DropSink(u32);
    impl platform::AudioSink for DropSink {
        fn rate(&self)->u32 {audio::RATE}
        fn pending(&self)->usize { if self.0 < 100 {0} else {audio::RATE as usize} }
        fn submit(&mut self,_:&[i16]) {self.0+=1;}
    }
    let mut window=Window(0);
    let mut sink=DropSink(0);
    let mut o=options("",None);
    o.no_log=true;
    o.frames=2;
    crate::run(&mut window,&Clock,Some(&mut sink),&o).unwrap();
    assert_eq!((window.0, sink.0), (2, 2));
}


#[test]
fn an_unwritable_file_is_an_error_and_a_failed_record_is_not_cleared() {
    let mut same = options("", Some(temp("alias")));
    same.record = same.log.clone();
    assert!(crate::try_play(&same).is_err());
    let bad = Some(std::env::temp_dir().to_string_lossy().to_string());
    assert!(crate::try_play(&options("", bad.clone())).is_err());
    let mut g = journaled();
    g.records = Some(vec!["pending".to_string()]);
    assert!(crate::keep_records(&mut g, &bad).is_err());
    assert_eq!(g.records.unwrap(), ["pending"]);
}

#[test]
fn the_player_can_confirm_a_story_by_seeing_it_once() {
    let mut g = journaled();
    let f = world::social::deed(world::Verb::Steal, PersonId(1), world::Ref::Person(PersonId(2)),
        world::Thing::Coins(7), kernel::PlaceId(1), g.sim.now().day() as u32);
    g.soc.minds.tell(PersonId(3), g.player, f, g.sim.now());
    assert!(g.soc.minds.holds(g.player, &f).is_some());
    assert!(!g.soc.minds.has_seen(g.player, &f));
    g.witness(f, 0, None);
    assert!(g.soc.minds.has_seen(g.player, &f));
    let count = g.journal.len();
    g.witness(f, 0, None);
    assert_eq!(g.journal.len(), count);
}

#[test]
fn simultaneous_shocks_keep_their_own_sources_when_retold() {
    let mut g = journaled();
    let at = g.player_tile();
    let kind = sim::ShockKind::Fright;
    let mut origins = vec![];
    for incident in [18, 19] {
        let shock = sim::Happening::Shock { kind, at, strength: kernel::Unit::HALF, incident };
        origins.push(g.journal.happening(&shock, g.sim.world(), None).unwrap());
    }
    for (i, incident) in [18, 19].into_iter().enumerate() {
        let news = sim::Happening::News { from: PersonId(1), to: PersonId(2), incident };
        let told = g.journal.happening(&news, g.sim.world(), None).unwrap();
        assert_eq!(log_of(&g).causes_of(told), [origins[i]]);
    }
}
