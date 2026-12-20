//! The probe's parser and executor, on a `Game` directly, and one loopback socket.

use super::*;
use crate::game::Game;
use crate::known::How;
use crate::screen::Screen;
use kernel::{PersonId, PlaceId};
use sim::Facing;
use std::io::Write;
use std::net::TcpStream;
use town::organic::SpeechMode;
use world::{Params, PlaceKind, Pos, Tile};

/// The demo town at noon, with the screen cut by the default table.
fn noon() -> Game {
    let mut g = Game::new(&Params { seed: 1, size: 44, people: 16, ..Params::default() }, 32);
    g.sim.advance(6 * 3600);
    g.screen = Screen::from_table(crate::screen::TABLE).unwrap();
    g
}

/// The town at the first hour from noon on that somebody is in the tavern, and it is open.
fn busy_tavern() -> Game {
    for hour in 0..11 {
        let mut g = Game::new(&Params { seed: 1, size: 44, people: 16, ..Params::default() }, 32);
        g.screen = Screen::from_table(crate::screen::TABLE).unwrap();
        g.catch_up_town((6 + hour) * 3600);
        let id = tavern(&g);
        if (10..23).contains(&g.sim.now().hour()) && g.inside(id).len() >= 2 {
            return g;
        }
    }
    panic!("nobody is ever in the tavern");
}

fn machine() -> Machine {
    Machine::new(0, None).unwrap()
}

fn has(lines: &[String], head: &str) -> bool {
    lines.iter().any(|l| l.starts_with(head))
}

fn text(lines: &[String]) -> String {
    lines.join("\n")
}

/// Somebody outdoors, with the player put at their feet.
fn somebody(g: &mut Game) -> PersonId {
    let who = (0..g.player.0).map(PersonId).find(|p| g.sim.bodies()[p.index()].inside.is_none()).expect("somebody outdoors");
    (g.x, g.y) = g.feet(who);
    who
}

fn tavern(g: &Game) -> PlaceId {
    g.sim.world().places.iter().find(|p| p.kind == PlaceKind::Tavern).unwrap().id
}

#[test]
fn every_command_parses_and_the_rest_is_refused() {
    assert_eq!(parse("ping"), Ok(Cmd::Ping));
    assert_eq!(parse("PING\r\n"), Ok(Cmd::Ping));
    assert_eq!(parse("state"), Ok(Cmd::State));
    assert_eq!(parse("look"), Ok(Cmd::Look));
    assert_eq!(parse("walk n"), Ok(Cmd::Walk(Dir::N, 1)));
    assert_eq!(parse("walk e tiles=3"), Ok(Cmd::Walk(Dir::E, 3)));
    assert_eq!(parse("walk south 4"), Ok(Cmd::Walk(Dir::S, 4)));
    assert!(parse("walk").is_err() && parse("walk q").is_err() && parse("walk n tiles=0").is_err() && parse("walk n tiles=x").is_err());
    assert_eq!(parse("goto tavern"), Ok(Cmd::Goto(Dest::Place("tavern".into()))));
    assert_eq!(parse("goto The Ember Plow"), Ok(Cmd::Goto(Dest::Place("The Ember Plow".into()))));
    assert_eq!(parse("goto 12,34"), Ok(Cmd::Goto(Dest::Tile(12, 34))));
    assert_eq!(parse("goto -3, 4"), Ok(Cmd::Goto(Dest::Tile(-3, 4))));
    assert!(parse("goto").is_err());
    assert_eq!(parse("face w"), Ok(Cmd::Face(Dir::W)));
    assert!(parse("face").is_err());
    assert_eq!(parse("act"), Ok(Cmd::Act));
    assert_eq!(parse("help"), Ok(Cmd::Help));
    assert_eq!(parse("inventory"), Ok(Cmd::Inventory));
    assert_eq!(parse("inv"), Ok(Cmd::Inventory));
    assert_eq!(parse("examine"), Ok(Cmd::Examine));
    assert_eq!(parse("key z"), Ok(Cmd::Key("z".into(), 1)));
    assert_eq!(parse("key Right frames=30"), Ok(Cmd::Key("Right".into(), 30)));
    assert!(parse("key bogus").is_err() && parse("key").is_err());
    assert_eq!(parse("type Hello  there"), Ok(Cmd::Type("Hello  there".into())));
    assert_eq!(parse("say Hello 🙂"), Ok(Cmd::Say("Hello 🙂".into())));
    assert_eq!(parse(r#"say "He said \"hi\"""#), Ok(Cmd::Say("He said \"hi\"".into())));
    assert_eq!(parse("call Hey!"), Ok(Cmd::Call("Hey!".into())));
    assert_eq!(parse("whisper cook psst"), Ok(Cmd::Whisper("cook psst".into())));
    assert!(parse("whisper psst").is_err());
    assert!(parse("say").is_err() && parse("say   ").is_err());
    assert_eq!(parse("wait minutes=5"), Ok(Cmd::WaitMinutes(5)));
    assert_eq!(parse("wait frames=12"), Ok(Cmd::WaitFrames(12)));
    assert_eq!(parse("wait reply secs=10"), Ok(Cmd::WaitReply(10)));
    assert!(parse("wait").is_err() && parse("wait minutes").is_err() && parse("wait soon").is_err());
    assert_eq!(parse("step frames=3"), Ok(Cmd::Step(3)));
    assert!(parse("step").is_err());
    assert_eq!(parse("research id=7"), Ok(Cmd::Research(7)));
    assert!(parse("research").is_err());
    assert_eq!(parse("shot D:/a b/c.bmp"), Ok(Cmd::Shot("D:/a b/c.bmp".into())));
    assert_eq!(parse("quit"), Ok(Cmd::Quit));
    assert!(parse("dance").unwrap_err().contains("unknown command"));
    assert!(parse("").is_err() && parse("   ").is_err());
}

#[test]
fn values_are_quoted_and_escaped_and_words_read_them_back() {
    assert_eq!(value("plain"), "plain");
    assert_eq!(value("two words"), "\"two words\"");
    assert_eq!(value(""), "\"\"");
    assert_eq!(value(r#"a"b\c"#), r#""a\"b\\c""#);
    assert_eq!(value("a=b"), "\"a=b\"");
    assert_eq!(words(r#"id=11 name="Wila Woldham" x"#).unwrap(), ["id=11", "name=Wila Woldham", "x"]);
    assert_eq!(words(r#"t="say \"hi\" \\ there""#).unwrap(), ["t=say \"hi\" \\ there"]);
    assert!(words("a \"b").is_err());
    let row = Row::new("line").kv("who", "You").kv("text", "He said \"no\"").done();
    assert_eq!(row, r#"line who=You text="He said \"no\"""#);
    let back = words(&row).unwrap();
    assert_eq!(back, ["line", "who=You", "text=He said \"no\""]);
}

#[test]
fn the_probe_options_are_read() {
    let a = |l: &[&str]| Args::read(&l.iter().map(|s| s.to_string()).collect::<Vec<_>>());
    assert_eq!(a(&[]), Ok(Args::default()));
    assert_eq!(a(&["--probe-port", "47110"]).unwrap().port, Some(47110));
    let both = a(&["--seed", "3", "--probe-port", "9", "--no-window", "--probe-log", "p.log"]).unwrap();
    assert_eq!((both.port, both.no_window, both.log.as_deref()), (Some(9), true, Some("p.log")));
    assert!(a(&["--no-window"]).is_err() && a(&["--probe-port", "x"]).is_err() && a(&["--probe-port"]).is_err());
}

#[test]
fn state_lists_the_player_the_time_the_focus_and_the_people_and_names_only_the_known() {
    let mut g = noon();
    let who = somebody(&mut g);
    let mut m = machine();
    let s = m.run(&mut g, "state");
    assert!(s[0].starts_with("time day=61 clock=12:00 frame=0"), "{}", s[0]);
    assert!(s[1].starts_with("player x="), "{}", s[1]);
    assert!(s[1].contains("inside=0") && s[1].contains("facing=s") && s[1].contains("health=well") && s[1].contains("coins=40"), "{}", s[1]);
    assert_eq!(s[2], "focus part=world");
    let mine = |s: &[String]| s.iter().find(|l| l.starts_with(&format!("person id={} ", who.0))).cloned();
    let row = mine(&s).expect("the person at the player's feet is listed");
    let name = g.sim.world().person(who).name.clone();
    assert!(row.contains("desc=") && !row.contains("name="), "{row}");
    assert!(!text(&s).contains(&name), "the name of a stranger is shown");
    assert!(row.contains(" dist=0 ") && row.contains("activity=") && row.contains("expression="), "{row}");
    assert!(has(&s, "card title=") && !has(&s, "input"));
    // Once the face is tied to the name, the name is shown.
    g.known.introduce(who, How::Greeted, 0);
    let row = mine(&m.run(&mut g, "state")).unwrap();
    assert!(row.contains(&format!("name=\"{name}\"")) && !row.contains("desc="), "{row}");
    // `look` is the people and things only.
    let look = m.run(&mut g, "look");
    assert!(!look.is_empty() && look.iter().all(|l| l.starts_with("person ") || l.starts_with("thing ")));
    assert_eq!(m.run(&mut g, "ping"), ["pong"]);
    assert!(m.run(&mut g, "dance")[0].starts_with("err "));
}

#[test]
fn goto_tavern_arrives_inside_it_and_a_wall_stops_a_walk() {
    let mut g = noon();
    let mut m = machine();
    let r = m.run(&mut g, "goto tavern");
    assert!(r[0].starts_with("arrived x="), "{r:?}");
    let name = g.sim.world().place(tavern(&g)).name.clone();
    assert_eq!(g.room_place(), Some(tavern(&g)));
    assert!(r[0].contains(&format!("place={}", value(&name))), "{r:?}");
    let s = m.run(&mut g, "state");
    assert!(s[1].contains("inside=1") && s[1].contains(&format!("place={}", value(&name))), "{}", s[1]);
    // Out again, and to the well by its kind word and a tile by its numbers.
    let r = m.run(&mut g, "goto well");
    assert!(r[0].starts_with("arrived") && g.room.is_none(), "{r:?}");
    let to = g.sim.world().places.iter().find(|p| p.kind == PlaceKind::Square).unwrap().entry;
    let r = m.run(&mut g, &format!("goto {},{}", to.x, to.y));
    assert!(r[0].starts_with("arrived") && g.player_tile() == to, "{r:?} {:?}", g.player_tile());
    assert!(m.run(&mut g, "goto Nowhere At All")[0].starts_with("err unknown place"));
    assert!(m.run(&mut g, "goto 0,0")[0].starts_with("err"), "a tree is no place to stand");

    // A tile with a wall (not a door) to its north: walking north is blocked at once.
    let map = &g.sim.world().map;
    let size = map.size();
    let spot = (1..size).flat_map(|y| (0..size).map(move |x| (x, y))).map(|(x, y)| Pos::new(x, y)).find(|&p| {
        let n = Pos::new(p.x, p.y - 1);
        map.walkable(p) && map.get(p) != Tile::Door && !map.walkable(n) && map.get(n) != Tile::Door
    });
    let spot = spot.expect("somewhere has a wall to its north");
    g.place_player(&format!("{},{}", spot.x, spot.y));
    let r = m.run(&mut g, "walk n tiles=20");
    assert!(r[0].starts_with("blocked at x="), "{r:?}");
    // Open ground to the south or elsewhere lets a tile be walked.
    let moved = ["walk s", "walk e", "walk w"].iter().any(|c| m.run(&mut g, c)[0].starts_with("moved tiles=1 x="));
    assert!(moved);
}

#[test]
fn with_the_living_world_the_player_speaks_is_answered_and_examines_a_table() {
    let mut g = busy_tavern();
    g.enable_living();
    let mut m = machine();
    assert!(m.run(&mut g, "goto tavern")[0].starts_with("arrived"));
    near_person(&mut g, &mut m);
    let said = m.run(&mut g, "say Hello 🙂");
    assert_eq!(said, ["said text=\"Hello 🙂\""]);
    let r = m.run(&mut g, "wait reply secs=10");
    assert!(r.iter().any(|l| l.starts_with("line ") && l.contains("src=heard")), "{r:?}");
    assert!(!r.iter().any(|l| l.starts_with("timeout")));
    let s = m.run(&mut g, "state");
    assert!(s.iter().any(|l| l.starts_with("line ") && l.contains("src=said")), "{s:?}");
    assert!(has(&s, "thing id="), "a tavern has things in it");
    assert!(m.run(&mut g, "whisper Nobodyhere psst")[0].starts_with("err"));

    // Beside each table, examine: some table has something on it, and nobody's name is said.
    let tables: Vec<Pos> = g.room.as_ref().unwrap().things.iter().filter(|t| t.0 == crate::room::Furn::Table).map(|t| t.1).collect();
    let mut listed = Vec::new();
    for t in tables {
        let r = m.run(&mut g, &format!("goto {},{}", t.x, t.y + 1));
        assert!(r[0].starts_with("arrived"), "{r:?}");
        let e = m.run(&mut g, "examine");
        assert!(e[0].starts_with("examined text="), "{e:?}");
        listed.extend(e.iter().filter(|l| l.starts_with("item ")).cloned());
        for p in &g.sim.world().people {
            for part in p.name.split_whitespace() {
                assert!(!text(&e).split(|c: char| !c.is_alphabetic()).any(|w| w == part), "{e:?} names {part}");
            }
        }
        assert!(!text(&e).to_lowercase().contains("owner"));
    }
    assert!(!listed.is_empty(), "no table had anything on it");
    // Outside a room, or without the living world, there is nothing to examine.
    let mut off = noon();
    assert!(machine().run(&mut off, "examine")[0].starts_with("err"));
}

#[test]
fn the_free_line_and_the_keys_are_driven_like_a_players() {
    let mut g = noon();
    let mut m = machine();
    assert!(m.run(&mut g, "type hi")[0].starts_with("err"), "no free line without the living world");
    g.enable_living();
    assert_eq!(m.run(&mut g, "type Hi 🙂 there"), ["typed text=\"Hi 🙂 there\" cursor=10"]);
    assert_eq!(m.run(&mut g, "state").iter().find(|l| l.starts_with("focus")).unwrap(), "focus part=line");
    assert!(m.run(&mut g, "state").iter().any(|l| l == "input text=\"Hi 🙂 there\" cursor=10"));
    assert!(m.run(&mut g, "call Hey!")[0].starts_with("called"));
    // Walking takes the keys back from the line.
    let r = m.run(&mut g, "walk e");
    assert!(r[0].starts_with("moved") || r[0].starts_with("blocked"), "{r:?}");
    assert_eq!(m.run(&mut g, "state")[2], "focus part=world");
    assert_eq!(m.run(&mut g, "face w"), ["facing dir=w"]);
    assert_eq!(g.facing, Facing::Left);
    assert!(m.run(&mut g, "key bogus")[0].starts_with("err"));
    // Act next to a person opens the list of offers, and the card says so.
    let who = somebody(&mut g);
    let r = m.run(&mut g, "act");
    assert_eq!(r[0], "acted");
    assert!(g.offer.is_some() && r.iter().any(|l| l.starts_with("card ")), "{r:?} {who:?}");
    let r = m.run(&mut g, "key Esc");
    assert!(r[0].starts_with("key name=Esc") && g.offer.is_none(), "{r:?}");
    let before = g.age;
    assert_eq!(m.run(&mut g, "step frames=5")[0], "stepped frames=5");
    assert_eq!(g.age, before + 5);
    let r = m.run(&mut g, "wait minutes=2");
    assert!(r[0].starts_with("waited minutes=2"), "{r:?}");
    assert!(m.run(&mut g, "research id=0")[0].starts_with("err research is off"));
}

/// Walks to a tile beside the nearest other person of the player's room; their `person` line.
fn near_person(g: &mut Game, m: &mut Machine) -> String {
    let people: Vec<String> = m.run(g, "look").into_iter().filter(|l| l.starts_with("person ")).collect();
    for p in people {
        let w = words(&p).unwrap();
        let get = |k: &str| w.iter().find_map(|x| x.strip_prefix(&format!("{k}="))).unwrap().parse::<i32>().unwrap();
        let (x, y) = (get("x"), get("y"));
        for (dx, dy) in [(0, 1), (1, 0), (-1, 0), (0, -1)] {
            if m.run(g, &format!("goto {},{}", x + dx, y + dy))[0].starts_with("arrived") {
                return p;
            }
        }
    }
    panic!("nobody to stand beside");
}

/// The same commands twice from a fresh game.
fn session(commands: &[&str]) -> (Vec<Vec<String>>, u64) {
    let mut g = noon();
    g.enable_living();
    let mut m = machine();
    let out = commands.iter().map(|c| m.run(&mut g, c)).collect();
    (out, g.hash())
}

#[test]
fn the_same_commands_give_the_same_state_twice() {
    let commands = ["state", "goto tavern", "state", "say Hello", "wait reply secs=20", "walk s tiles=2", "wait minutes=3", "step frames=40", "goto square", "look", "state"];
    let (a, ha) = session(&commands);
    let (b, hb) = session(&commands);
    assert_eq!(a, b);
    assert_eq!(ha, hb);
    assert_ne!(a[0], a[10], "time passed");
}

#[test]
fn every_command_that_changes_input_is_logged_with_its_frame() {
    let path = std::env::temp_dir().join(format!("uknown-probe-{}.log", std::process::id()));
    let mut g = noon();
    let mut m = Machine::new(0, path.to_str()).unwrap();
    for c in ["state", "ping", "walk e", "step frames=3", "face n"] {
        m.run(&mut g, c);
    }
    let log = std::fs::read_to_string(&path).unwrap();
    let _ = std::fs::remove_file(&path);
    let lines: Vec<&str> = log.lines().collect();
    assert_eq!(lines.len(), 3, "{log}");
    assert!(lines[0].starts_with("frame=0 walk e"), "{log}");
    assert!(lines[1].ends_with("step frames=3") && lines[2].ends_with("face n"));
}

#[test]
fn a_client_on_loopback_is_answered_line_by_line_and_the_game_closes_on_quit() {
    use std::io::{BufRead, BufReader};
    let mut probe = Probe::open(0, None, 0).unwrap();
    assert!(probe.listener.local_addr().unwrap().ip().is_loopback() && probe.port() != 0);
    let mut g = noon();
    let mut client = TcpStream::connect(("127.0.0.1", probe.port())).unwrap();
    client.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
    client.write_all(b"ping\nwalk e tiles=1\nnonsense\nquit\n").unwrap();
    let mut reader = BufReader::new(client);
    let mut frames = 0;
    let mut closed = false;
    while !closed && frames < 500 {
        closed = probe.poll(&mut g);
        if probe.busy() {
            g.step();
        }
        frames += 1;
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    assert!(closed, "quit did not close the game");
    let mut got = Vec::new();
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap() == 0 {
            break;
        }
        got.push(line.trim_end().to_string());
        if got.last().map(String::as_str) == Some("end") && got.iter().filter(|l| *l == "end").count() == 4 {
            break;
        }
    }
    assert_eq!(got[..2], ["pong", "end"]);
    assert!(got[2].starts_with("moved tiles=1 x=") || got[2].starts_with("blocked at x="), "{got:?}");
    assert_eq!(got[3], "end");
    assert!(got[4].starts_with("err unknown command nonsense") && got[5] == "end");
    assert_eq!(got[6..], ["bye", "end"]);
}

#[test]
fn help_lists_every_command_word() {
    let text = super::help().join("\n");
    for word in ["help", "ping", "state", "look", "inventory", "walk", "goto", "face", "act", "examine", "key", "type", "say", "call", "wait", "step", "research", "speech", "shot", "quit"] {
        assert!(text.contains(word), "help does not mention {word}");
    }
}

/// The living town with the player at somebody's feet, their name known; the first name.
fn beside_named() -> (Game, PersonId, String) {
    let mut g = noon();
    g.enable_living();
    let who = somebody(&mut g);
    g.sim.set_player(g.player_tile());
    g.known.introduce(who, How::Greeted, 0);
    let first = g.sim.world().person(who).name.split(' ').next().unwrap().to_string();
    (g, who, first)
}

#[test]
fn say_goes_through_the_slash_parser_and_refuses_what_cannot_go() {
    let (mut g, _, first) = beside_named();
    let mut m = machine();
    let r = m.run(&mut g, &format!("say /to {first} Do you have bread?"));
    assert!(r[0].starts_with("said "), "{r:?}");
    let s = m.run(&mut g, "state");
    assert!(s.iter().any(|l| l.contains("say to") && l.contains("Do you have bread?")), "{s:?}");
    assert!(m.run(&mut g, "say /x hi")[0].starts_with("err"));
    assert!(m.run(&mut g, "say /to Zzyzx hi")[0].starts_with("err"));
    assert!(m.run(&mut g, "say /w Zzyzx hi")[0].starts_with("err"));
    let s = text(&m.run(&mut g, "state"));
    assert!(!s.contains("Zzyzx"), "{s}");
}

#[test]
fn a_whisper_refusal_is_no_chat_line() {
    let (mut g, _, _) = beside_named();
    let mut m = machine();
    assert!(m.run(&mut g, "whisper Zzyzx psst")[0].starts_with("err"));
    assert!(m.run(&mut g, "say /w Zzyzx psst")[0].starts_with("err"));
    let s = m.run(&mut g, "state");
    assert!(!s.iter().any(|l| l.starts_with("line ") && l.contains("Nobody near")), "{s:?}");
    assert!(g.send("/w Zzyzx psst").is_none());
    let s = m.run(&mut g, "state");
    assert!(!s.iter().any(|l| l.starts_with("line ") && l.contains("Nobody near")), "{s:?}");
    assert!(has(&s, "toast "));
}

#[test]
fn state_has_terrain_and_project_lines_with_the_living_world() {
    let mut g = Game::new(&Params { seed: 1, size: 44, people: 16, scenario: world::Scenario::Road, ..Params::default() }, 32);
    g.screen = Screen::from_table(crate::screen::TABLE).unwrap();
    g.enable_living();
    g.catch_up_town(20 * 86400);
    let s = machine().run(&mut g, "state");
    assert!(has(&s, "terrain rev="), "{s:?}");
    let n = g.life.projects().list().len();
    assert_eq!(s.iter().filter(|l| l.starts_with("project id=")).count(), n);
    for l in s.iter().filter(|l| l.starts_with("project id=")) {
        assert!(l.contains(" kind=road state=") && l.contains(" tiles=") && l.contains(" day="), "{l}");
    }
    // Coins are the purse.
    let p = s.iter().find(|l| l.starts_with("player ")).unwrap();
    let purse = p.split("purse=").nth(1).unwrap().split(' ').next().unwrap();
    assert!(p.contains(&format!("coins={purse}")), "{p}");
}

#[test]
fn close_returns_the_keys_to_the_world() {
    let (mut g, _, _) = beside_named();
    let mut m = machine();
    // A talk opens, then everything says busy until `close`.
    g.facing = Facing::Left;
    let _ = m.run(&mut g, "act");
    if g.busy() {
        let w = m.run(&mut g, "type x");
        assert!(w[0].contains("send `close`"), "{w:?}");
        assert_eq!(m.run(&mut g, "close"), ["closed focus=world"]);
        assert!(!g.busy());
    }
    // Typing in the line is closed too.
    let _ = m.run(&mut g, "type hello");
    assert_eq!(m.run(&mut g, "close"), ["closed focus=world"]);
    assert!(!g.say.line);
}

#[test]
fn examine_lists_every_surface_in_front() {
    let mut g = busy_tavern();
    g.enable_living();
    let mut m = machine();
    assert!(m.run(&mut g, "goto tavern")[0].starts_with("arrived"));
    let surfaces = |g: &Game| {
        let here = g.player_tile();
        g.room.as_ref().unwrap().things.iter().filter(|t| matches!(t.0, crate::room::Furn::Table | crate::room::Furn::Counter | crate::room::Furn::Shelf) && t.1.steps_to(here) <= 4).count()
    };
    let n = surfaces(&g);
    assert!(n >= 1);
    let mut best = 0;
    for f in ["n", "s", "e", "w"] {
        m.run(&mut g, &format!("face {f}"));
        let e = m.run(&mut g, "examine");
        if e[0].starts_with("examined") {
            best = best.max(e[0].matches("On the ").count() + e[0].matches("Nothing is on").count());
        }
    }
    assert!(best >= 1);
}

#[test]
fn speech_is_parsed_with_its_count() {
    assert_eq!(parse("speech"), Ok(Cmd::Speech(10)));
    assert_eq!(parse("speech n=5"), Ok(Cmd::Speech(5)));
    assert_eq!(parse("speech 3"), Ok(Cmd::Speech(3)));
    assert!(parse("speech n=0").is_err() && parse("speech n=999").is_err() && parse("speech n=x").is_err());
}

/// The living town with the player beside somebody in the tavern, and the speech mode given.
fn organic_tavern(mode: SpeechMode) -> (Game, Machine) {
    let mut g = busy_tavern();
    g.life.set_speech_mode(mode);
    g.enable_living();
    let mut m = machine();
    assert!(m.run(&mut g, "goto tavern")[0].starts_with("arrived"));
    near_person(&mut g, &mut m);
    (g, m)
}

#[test]
fn the_player_sees_own_organic_speech_as_text_with_its_address() {
    let (mut g, mut m) = organic_tavern(SpeechMode::Organic);
    assert_eq!(m.run(&mut g, "say Good day"), ["said text=\"Good day\""]);
    let s = m.run(&mut g, "state");
    let speech: Vec<&String> = s.iter().filter(|l| l.starts_with("speech ")).collect();
    assert!(speech.iter().any(|l| l.contains(" to=open ") && l.contains(" from=You ") && l.contains("text=\"Good day\"")), "{s:?}");
    // The player view names no internal id of a person, and no original emission.
    assert!(!text(&s).contains("PersonId") && !text(&s).contains("emit "), "{s:?}");
}

#[test]
fn speech_n_lists_the_last_player_view_lines() {
    let (mut g, mut m) = organic_tavern(SpeechMode::Organic);
    for line in ["say One", "say Two", "say Three"] {
        m.run(&mut g, line);
    }
    let all: Vec<String> = m.run(&mut g, "state").into_iter().filter(|l| l.starts_with("speech ")).collect();
    assert!(all.len() >= 3, "{all:?}");
    assert_eq!(m.run(&mut g, "speech n=2"), all[all.len() - 2..].to_vec());
    assert_eq!(m.run(&mut g, "speech"), all[all.len().saturating_sub(10)..].to_vec());
    // The player's three lines are there, in the order said (a townsperson may answer among them).
    let own: Vec<&String> = all.iter().filter(|l| l.contains(" from=You ")).collect();
    assert!(own.len() >= 3 && own[own.len() - 3].ends_with(" text=One") && own[own.len() - 1].ends_with(" text=Three"), "{all:?}");
}

#[test]
fn the_player_view_has_no_emit_or_delivery_lines_without_research() {
    let (mut g, mut m) = organic_tavern(SpeechMode::Organic);
    m.run(&mut g, "say Good day");
    m.run(&mut g, "wait reply secs=10");
    let s = m.run(&mut g, "state");
    assert!(has(&s, "speech "), "{s:?}");
    assert!(!s.iter().any(|l| l.starts_with("emit ") || l.starts_with("delivery ")), "{s:?}");
    assert!(!m.run(&mut g, "speech").iter().any(|l| l.starts_with("emit ") || l.starts_with("delivery ")));

    // With --research the same game also shows every record, the original words included.
    g.enable_research();
    m.run(&mut g, "say Good evening");
    let r = m.run(&mut g, "state");
    assert!(r.iter().any(|l| l.starts_with("emit ") && l.contains("text=\"Good evening\"")), "{r:?}");
    assert!(r.iter().filter(|l| l.starts_with("delivery ")).all(|l| l.contains(" listener=") && l.contains(" clarity=")), "{r:?}");
}

#[test]
fn a_line_said_in_view_shows_a_bubble_over_its_speaker_as_text() {
    let (mut g, mut m) = organic_tavern(SpeechMode::Organic);
    m.run(&mut g, "say Good day");
    m.run(&mut g, "step frames=2");
    let s = m.run(&mut g, "state");
    assert!(s.iter().any(|l| l.starts_with("bubble ") && l.contains(" over=You ") && l.contains(" kind=text")), "{s:?}");
}

#[test]
fn old_speech_shows_no_speech_or_bubble_lines() {
    let (mut g, mut m) = organic_tavern(SpeechMode::Old);
    m.run(&mut g, "say Good day");
    m.run(&mut g, "wait reply secs=10");
    m.run(&mut g, "step frames=2");
    let s = m.run(&mut g, "state");
    assert!(has(&s, "line "), "the chat still works: {s:?}");
    assert!(!s.iter().any(|l| ["speech ", "bubble ", "emit ", "delivery "].iter().any(|h| l.starts_with(h))), "{s:?}");
    assert!(m.run(&mut g, "speech")[0].starts_with("err speech is off"));
}
