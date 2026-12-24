use super::*;

/// A session from keys alone: walk to the board, read two entries, walk on, wait.
fn keyed() -> u64 {
    let o = Options { seed: 1, scale: 2, tile: 32, frames: 0, palette: 0, shot: None, size: 44, people: 16, warp: 0, mute: true, dev: false, keys: String::new(), board: 8, at: String::new(), record: None, log: None, no_log: false, demo: None, group_conversations: false, scenario: None, no_trial: false, living: None, road: false };
    let mut g = session(&o, false);
    let at = g.board.at;
    g.x = at.x * g.tile + g.tile / 2;
    g.y = (at.y + 1) * g.tile + g.tile * 3 / 4;
    feed(&mut g, "Z,Z,Z,Down,Z,X,D:40,S:20,Tab,Down,X,F4,Wait:300,F4,A:30");
    g.hash()
}

#[test]
fn the_same_keys_give_the_same_state_twice() {
    assert_eq!(keyed(), keyed());
}

fn rendered(s: &mut Sound, n: usize) -> i32 {
    let mut out = vec![0i16; n];
    s.music.render(&mut out);
    out.iter().map(|&x| (x as i32).abs()).max().unwrap_or(0)
}

fn heard(music: bool, effects: bool, walked: u32) -> i32 {
    let mut g = game::Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() }, 32);
    g.audible = audible::Audible { music, effects, volume: 100 };
    let mut s = Sound::new(&g);
    s.cues(&g);
    rendered(&mut s, 16384);
    g.walked = walked;
    s.cues(&g);
    rendered(&mut s, 2048);
    rendered(&mut s, 2048)
}

#[test]
fn music_off_is_near_silence_but_a_step_still_sounds() {
    assert!(heard(true, true, 0) > 8, "the music plays");
    assert!(heard(false, true, 0) <= 8, "music off: silence");
}

#[test]
fn effects_off_adds_no_step_note() {
    let step = |effects: bool| {
        let mut g = game::Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() }, 32);
        g.audible = audible::Audible { music: false, effects, volume: 100 };
        let mut s = Sound::new(&g);
        s.cues(&g);
        rendered(&mut s, 16384);
        g.walked = 1;
        s.cues(&g);
        rendered(&mut s, 600)
    };
    assert!(step(true) > 8, "a step sounds");
    assert!(step(false) <= 8, "effects off: no step");
}

#[test]
fn the_new_key_words_parse() {
    let keys = parse_keys("w,a,s,d,e,t,c,i,p,r,j,h:2");
    assert_eq!(keys, vec![
        (Some(Key::WalkUp), 1), (Some(Key::WalkLeft), 1), (Some(Key::WalkDown), 1), (Some(Key::WalkRight), 1),
        (Some(Key::Act), 1), (Some(Key::Talk), 1), (Some(Key::Page(0)), 1), (Some(Key::Page(1)), 1),
        (Some(Key::Page(2)), 1), (Some(Key::Page(3)), 1), (Some(Key::Page(4)), 1), (Some(Key::Hints), 2)]);
}

#[test]
fn the_page_key_words_parse() {
    let keys = parse_keys("PageUp, pagedown:3,PAGEUP");
    assert_eq!(keys, vec![(Some(Key::PageUp), 1), (Some(Key::PageDown), 3), (Some(Key::PageUp), 1)]);
}

#[test]
fn the_frame_size_is_read_apart_from_the_maps_size() {
    let args = |list: &[&str]| list.iter().map(|a| a.to_string()).collect::<Vec<_>>();
    assert_eq!(frame_size_of(&args(&[])), Ok((platform::DEFAULT_W, platform::DEFAULT_H)));
    assert_eq!(frame_size_of(&args(&["--size", "640x480"])), Ok((640, 480)));
    assert_eq!(frame_size_of(&args(&["--seed", "3", "--size", "1280x720"])), Ok((1280, 720)));
    assert_eq!(frame_size_of(&args(&["--size", "60"])), Ok((platform::DEFAULT_W, platform::DEFAULT_H)));
    assert!(frame_size_of(&args(&["--size", "10x480"])).is_err());
    assert!(frame_size_of(&args(&["--size", "axb"])).is_err());
    assert_eq!(parse_options(&args(&["--size", "1280x720"])).size, 44);
    assert_eq!(parse_options(&args(&["--size", "60"])).size, 60);
    assert!(layout_of(&args(&["--layout", "whole"]), (800, 600)).is_err(), "the whole frame is gone");
    let s = layout_of(&args(&["--layout", "split"]), (800, 600)).unwrap();
    assert_eq!((s.frame.w, s.frame.h, s.world.w + s.side.w), (800, 600, 800));
    let s = layout_of(&args(&[]), (1280, 720)).unwrap();
    assert_eq!((s.frame.w, s.world.w + s.side.w), (1280, 1280));
}

#[test]
fn the_world_is_fine_and_its_tiles_large_unless_told_otherwise() {
    let args = |list: &[&str]| list.iter().map(|a| a.to_string()).collect::<Vec<_>>();
    assert_eq!(fine_of(&args(&[])), Ok(2));
    assert_eq!(fine_of(&args(&["--fine", "1"])), Ok(1));
    assert_eq!(fine_of(&args(&["--seed", "3", "--fine", "2"])), Ok(2));
    assert!(fine_of(&args(&["--fine", "3"])).is_err());
    assert!(fine_of(&args(&["--fine"])).is_err());
    assert_eq!(parse_options(&args(&[])).tile, 64);
    for (given, tile) in [("16", 32), ("33", 32), ("48", 48), ("96", 96), ("200", 96)] {
        assert_eq!(parse_options(&args(&["--tile", given])).tile, tile, "--tile {given}");
    }
    assert_eq!(parse_options(&args(&["--fine", "1", "--seed", "7"])).seed, 7);
}

#[test]
fn the_player_is_organic_and_living_unless_told_otherwise() {
    use town::organic::SpeechMode::{Old, Organic};
    let args = |list: &[&str]| list.iter().map(|a| a.to_string()).collect::<Vec<_>>();
    // No flags: organic speech and the living world on.
    let plain = args(&[]);
    let o = parse_options(&plain);
    assert_eq!(speech_of(&plain, o.demo.is_some()), Ok(Organic));
    assert!(living_on(&o, Organic), "a plain launch has the living world on");
    // `--speech old` restores the old speech, and the living world stays off.
    let old = args(&["--speech", "old"]);
    let o = parse_options(&old);
    assert_eq!(speech_of(&old, o.demo.is_some()), Ok(Old));
    assert!(!living_on(&o, Old));
    // `--living off` turns the living world off and keeps organic speech.
    let off = args(&["--living", "off"]);
    let o = parse_options(&off);
    assert_eq!(speech_of(&off, o.demo.is_some()), Ok(Organic));
    assert!(!living_on(&o, Organic), "--living off is explicit");
    // `--speech old --living on` is old speech with the living world on.
    let mixed = args(&["--speech", "old", "--living", "on"]);
    let o = parse_options(&mixed);
    assert!(living_on(&o, speech_of(&mixed, false).unwrap()));
    // `--demo` keeps the old speech and the living world off, as before.
    let demo = args(&["--demo", "evening"]);
    let o = parse_options(&demo);
    assert_eq!(speech_of(&demo, o.demo.is_some()), Ok(Old));
    assert!(!living_on(&o, Old));
    // The road is living on, with or without `--speech`.
    let road = args(&["--scenario", "road", "--speech", "old"]);
    let o = parse_options(&road);
    assert!(living_on(&o, speech_of(&road, false).unwrap()));
    // A bad word or a missing value is an error, not a silent default.
    assert!(speech_of(&args(&["--speech", "loud"]), false).is_err());
    assert!(speech_of(&args(&["--speech"]), false).is_err());
}

#[test]
fn the_game_defaults_to_the_full_profile() {
    let args = |list: &[&str]| list.iter().map(|a| a.to_string()).collect::<Vec<_>>();
    // An empty argument list is the full game: net minds with the bandit, memory, belief about
    // belief, attention around the player, a neurotic leader, the living world, organic speech.
    let full = launch_args(&args(&[])).unwrap();
    assert_eq!(town::profile::profile_of(&[], default_profile(&[])).unwrap().name, "full");
    let research = research_options(&full).unwrap();
    assert!(research.minds.is_some() && research.affect);
    assert_eq!(speech_of(&full, false), Ok(town::organic::SpeechMode::Organic));
    assert!(living_on(&parse_options(&full), town::organic::SpeechMode::Organic));
    assert!(tasks::leader_of(&full).unwrap().is_some());
    for name in ["--memory", "--nested", "--attention"] {
        assert_eq!(switch_of(&full, name), Ok(Some(true)), "{name}");
    }
    // `--profile dev` is the game as it was: no option added.
    assert_eq!(launch_args(&args(&["--profile", "dev", "--seed", "3"])).unwrap(), args(&["--seed", "3"]));
    // An option by hand beats the profile; a demo keeps dev; a wrong name is an error naming the valid ones.
    let hand = launch_args(&args(&["--will", "rules", "--leader", "off", "--attention", "off"])).unwrap();
    assert!(research_options(&hand).unwrap().minds.is_none());
    assert!(tasks::leader_of(&hand).unwrap().is_none());
    assert_eq!(switch_of(&hand, "--attention"), Ok(Some(false)));
    assert_eq!(launch_args(&args(&["--demo", "evening"])).unwrap(), args(&["--demo", "evening"]));
    assert!(launch_args(&args(&["--profile", "fast"])).unwrap_err().contains("use full, dev, "));
    // The tests themselves run with no profile: the game as before.
    assert!(super::args().iter().all(|a| a != "--will"));
}

#[test]
fn attention_follows_the_player_step_by_step() {
    let mut g = session(&parse_options(&[]), false);
    assert!(g.life.attention().is_none(), "off unless asked");
    g.enable_attention();
    let start = g.life.attention().unwrap().focus();
    g.x += g.tile * 6;
    g.step();
    let now = g.life.attention().unwrap().focus();
    assert_eq!(now, g.spot());
    assert_ne!(now, start, "the focus moved with the player");
}

#[test]
fn keys_parse_with_holds_and_waits() {
    let keys = parse_keys("Z, Down,Right:30,wait:5,bogus,Esc");
    assert_eq!(keys, vec![(Some(Key::Confirm), 1), (Some(Key::Down), 1), (Some(Key::Right), 30), (None, 5), (Some(Key::Cancel), 1)]);
}
