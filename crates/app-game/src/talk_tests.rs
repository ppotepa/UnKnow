//! The free line of the chat: typing, saying, the thread and examining a table.

use crate::focus::Holder;
use crate::game::{Game, Offer, Target};
use crate::lines::{Source, Thread};
use crate::room::Furn;
use crate::{feed, parse_options, session, Options};
use kernel::PersonId;
use platform::Key;

/// The demo town of seed 1 with the living world on, the player at `at`.
fn options(at: &str, warp: u32) -> Options {
    Options {
        seed: 1, scale: 2, tile: 32, frames: 0, palette: 0, shot: None, size: 44, people: 16, warp, mute: true, dev: false,
        keys: String::new(), board: crate::board::DEFAULT_SIZE, at: at.to_string(), record: None, log: None, no_log: false, demo: None,
        group_conversations: false, scenario: None, no_trial: false, living: Some(true), road: false,
    }
}

/// The player inside the tavern two game hours after noon, when regulars sit there, with the
/// line given the keys.
fn in_the_tavern() -> Game {
    let mut g = session(&options("tavern", 120), false);
    g.hints_on = false;
    feed(&mut g, "W:40");
    assert!(g.room_place().is_some(), "the player did not get into the tavern");
    g
}

/// What the Here thread holds, as (source, speaker, words).
fn thread(g: &Game) -> Vec<(Source, Option<PersonId>, String)> {
    g.lines.in_thread(Thread::Here).map(|l| (l.source, l.speaker, l.text.clone())).collect()
}

fn frames(g: &mut Game, n: u32) {
    for _ in 0..n {
        g.step();
    }
}

#[test]
fn a_greeting_typed_in_the_tavern_is_kept_byte_for_byte_and_answered_in_time() {
    let mut g = in_the_tavern();
    // Someone outside may have spoken to the player on the way in: the view holds such a line back for up to
    // `HOLD_MAX` frames, so it reaches the thread after the player is inside. It is out before the line is said.
    frames(&mut g, crate::bubbles::HOLD_MAX as u32 + 30);
    feed(&mut g, "T");
    assert_eq!(g.focus.holder(), Holder::Composer);
    assert!(g.typing());
    // A greeting to the room (not addressed): anyone in the tavern may answer it.
    g.say.to = None;
    let words = "Hello 🙂";
    feed(&mut g, &format!("type:{words}"));
    assert_eq!(g.say.editor.text(), words);
    let said_at = g.sim.now();
    // The town talks on its own in the tavern, so what is new after the line is what it caused.
    let before = thread(&g);
    feed(&mut g, "Z");
    assert_eq!(g.say.editor.text(), "", "the line is empty after it is said");
    let said_line = thread(&g).into_iter().find(|l| l.0 == Source::Said && l.2 == words).expect("the line is in the thread");
    assert_eq!(said_line, (Source::Said, Some(g.player), words.to_string()), "the player's line, as typed");
    assert_eq!(said_line.2.as_bytes(), words.as_bytes());
    let fresh = |g: &Game| thread(g).into_iter().filter(|l| !before.contains(l)).collect::<Vec<_>>();
    let mut answered = None;
    // The view holds a reply back by up to `HOLD_MAX` frames before it shows in the thread.
    for _ in 0..12 + crate::bubbles::HOLD_MAX {
        if fresh(&g).iter().any(|l| l.0 == Source::Heard) {
            answered = Some(g.sim.now().since(said_at));
            break;
        }
        g.step();
    }
    let waited = answered.expect("nobody answered within two game minutes");
    assert!(waited <= 12 + crate::bubbles::HOLD_MAX, "the reply took {waited} game seconds");
    // Every reply is by someone in the room, and nothing but words and what can be seen is in the thread.
    for (source, who, text) in fresh(&g).iter().filter(|l| l.0 != Source::Said).cloned() {
        assert!(matches!(source, Source::Heard | Source::Saw), "{source:?}");
        if source == Source::Heard {
            assert!(g.with_player(who.unwrap()));
            assert!(!text.is_empty());
        } else {
            for bad in ["Attentive", "Responding", "Ignored", "Understood", "Heard", "reach"] {
                assert!(!text.contains(bad), "{text}");
            }
        }
    }
    // Nobody is named before the player has learnt the name (checked on what the line brought;
    // the town's own talk before it is not this test's).
    let names: Vec<String> = g.sim.world().people.iter().flat_map(|p| p.name.split(' ').map(str::to_string).collect::<Vec<_>>()).collect();
    for (_, _, text) in fresh(&g) {
        for n in &names {
            assert!(!text.split(|c: char| !c.is_alphabetic()).any(|w| w == n), "{text} names {n}");
        }
    }
}

#[test]
fn backspace_takes_a_whole_emoji_with_a_skin_tone_or_a_family_in_one_press() {
    let mut g = in_the_tavern();
    feed(&mut g, "T");
    feed(&mut g, "type:ok 👍🏽");
    g.key(Key::Backspace, true);
    g.key(Key::Backspace, false);
    assert_eq!(g.say.editor.text(), "ok ");
    let family = "👨\u{200D}👩\u{200D}👧\u{200D}👦";
    feed(&mut g, &format!("type:{family}"));
    assert_eq!(g.say.editor.text(), format!("ok {family}"));
    g.typed('\u{8}');
    assert_eq!(g.say.editor.text(), "ok ");
    // Letters that are keys of the game are typed, not obeyed.
    let at = (g.x, g.y);
    feed(&mut g, "W:20,E,T,H,C");
    assert_eq!((g.x, g.y), at, "typing walked the player");
    assert!(g.conv.is_none() && g.offer.is_none() && !g.hints_on);
    // Esc leaves the line, and the keys are the world's again.
    feed(&mut g, "X");
    assert_eq!(g.focus.holder(), Holder::World);
    assert!(!g.typing());
    feed(&mut g, "W:5");
    assert_ne!((g.x, g.y), at, "the world does not walk after leaving the line");
}

#[test]
fn a_line_said_far_from_everyone_gets_no_reply_and_the_thread_has_only_the_line() {
    let mut g = session(&options("", 120), false);
    g.hints_on = false;
    (g.x, g.y) = (-40_000, -40_000);
    g.sim.set_player(g.player_tile());
    // The player was set down by hand: the town is given the time a held reply needs (`HOLD_MAX`), so that
    // what it said at the old stand is out before the line is sent and only what the line brings is counted.
    frames(&mut g, crate::bubbles::HOLD_MAX as u32 + 30);
    feed(&mut g, "T|type:Is anyone out there?|Z");
    let sent = thread(&g).len();
    frames(&mut g, 90);
    let lines = thread(&g);
    let said: Vec<_> = lines.iter().filter(|l| l.0 == Source::Said).collect();
    assert_eq!(said.len(), 1, "{lines:?}");
    assert_eq!(*said[0], (Source::Said, Some(g.player), "Is anyone out there?".to_string()));
    assert!(lines.iter().skip(sent).all(|l| l.0 != Source::Heard), "a reply came: {:?}", &lines[sent..]);
}

#[test]
fn the_free_line_is_off_without_the_living_world_and_the_menu_talk_stays() {
    let mut o = options("", 0);
    o.living = Some(false);
    let mut g = session(&o, false);
    assert!(!g.say.on);
    g.key(Key::Menu, true);
    g.key(Key::Menu, false);
    assert_eq!(g.focus.holder(), Holder::Book, "Tab goes to the book as before");
    feed(&mut g, "type:ignored");
    assert_eq!(g.say.editor.text(), "");
    // With the line on (organic normal play), T opens the box to type in, and no person offers a menu talk.
    let mut g = in_the_tavern();
    let who = someone_in_reach(&mut g);
    g.key(Key::Talk, true);
    g.key(Key::Talk, false);
    assert!(g.conv.is_none() && g.typing(), "T opens the box to type in");
    g.key(Key::Cancel, true);
    g.key(Key::Cancel, false);
    assert!(!g.typing());
    assert_eq!(g.offers(Target::Person(who)).first(), Some(&Offer::Talk), "a person offers Talk first");
}

/// Puts the player at the feet of someone outdoors or in the room, so that they are in reach.
fn someone_in_reach(g: &mut Game) -> PersonId {
    let who = (0..g.player.0).map(PersonId).find(|&p| g.with_player(p)).expect("someone with the player");
    (g.x, g.y) = g.feet(who);
    g.nearest().expect("someone in reach")
}

#[test]
fn t_in_organic_play_opens_the_typed_line_addressed_to_the_nearest_person() {
    let mut g = in_the_tavern();
    assert!(g.typed_talk());
    let near = someone_in_reach(&mut g);
    feed(&mut g, "T");
    assert!(g.typing() && g.conv.is_none() && g.offer.is_none(), "T opens the typed line, not a menu talk");
    assert_eq!(g.say.to, Some(near), "the line is addressed to the nearest person");
}

/// Decision 364: a typed line stays with the partner of the open talk while in reach; the one walked up to (within the
/// nearest reach, two tiles) takes it only when the partner is not within it; with no talk open the nearest is addressed.
/// Outdoors, the player stands at the feet of a person `a` with another `b` for whom `at(g, a, b)` gives the place the
/// player then stands at; a talk is opened with `a` first. `b` is `None` when no two people in the town fit.
fn talk_then_stand(at: impl Fn(&Game, PersonId, PersonId) -> Option<(i32, i32)>) -> (Game, PersonId, Option<PersonId>) {
    let mut g = session(&options("", 120), false);
    let everyone: Vec<PersonId> = (0..g.player.0).map(PersonId).collect();
    let mut found = None;
    'search: for &a in &everyone {
        (g.x, g.y) = g.feet(a);
        if !g.with_player(a) {
            continue;
        }
        for &b in &everyone {
            if b != a && g.with_player(b) {
                if let Some(xy) = at(&g, a, b) {
                    found = Some((a, b, xy));
                    break 'search;
                }
            }
        }
    }
    let Some((a, b, xy)) = found else { return (g, PersonId(0), None) };
    (g.x, g.y) = g.feet(a);
    assert_eq!(g.life.chat().engaged(g.player), None, "no talk is open yet");
    feed(&mut g, "T");
    assert_eq!(g.say.to, Some(a), "with no talk open the nearest is addressed");
    feed(&mut g, "type:Hello|Z");
    frames(&mut g, 2 * crate::bubbles::HOLD_MAX as u32);
    assert_eq!(g.life.chat().engaged(g.player), Some(a), "the talk with the one addressed is open");
    // People move while the talk runs: the place is asked for again, at where they stand now.
    (g.x, g.y) = at(&g, a, b).unwrap_or(xy);
    (g, a, Some(b))
}

fn gap(g: &Game, p: PersonId, q: PersonId) -> i32 {
    let (a, b) = (g.feet(p), g.feet(q));
    (a.0 - b.0).abs().max((a.1 - b.1).abs())
}

#[test]
fn the_partner_keeps_the_line_when_nobody_else_is_within_two_tiles() {
    let (mut g, a, b) = talk_then_stand(|g, a, b| (gap(g, a, b) > 2 * g.tile).then(|| g.feet(a)));
    b.expect("a second person farther than two tiles from the partner");
    assert!(g.close_by(a).is_some() && g.close_by(b.unwrap()).is_none());
    feed(&mut g, "T");
    assert_eq!(g.say.to, Some(a));
}

#[test]
fn the_partner_keeps_the_line_when_both_are_within_two_tiles() {
    // The player stands a third of the way from the second person to the partner: both within two tiles, the second nearer.
    let (mut g, a, b) = talk_then_stand(|g, a, b| {
        let (pa, pb) = (g.feet(a), g.feet(b));
        (gap(g, a, b) > 0 && gap(g, a, b) <= 3 * g.tile).then(|| (pb.0 + (pa.0 - pb.0) / 3, pb.1 + (pa.1 - pb.1) / 3))
    });
    let b = b.expect("a second person within three tiles of the partner");
    assert!(g.close_by(a).is_some() && g.close_by(b).is_some() && g.nearest() == Some(b));
    feed(&mut g, "T");
    assert_eq!(g.say.to, Some(a), "two people near: the partner, not the nearest");
}

#[test]
fn the_one_walked_up_to_takes_the_line_when_the_partner_is_farther_than_two_tiles() {
    let (mut g, a, b) = talk_then_stand(|g, a, b| (gap(g, a, b) > 2 * g.tile).then(|| g.feet(b)));
    let b = b.expect("a second person farther than two tiles from the partner");
    assert!(g.close_by(a).is_none() && g.nearest() == Some(b));
    feed(&mut g, "T");
    assert_eq!(g.say.to, Some(b));
}

#[test]
fn t_in_organic_play_with_nobody_in_reach_opens_the_line_to_nobody() {
    let mut g = session(&options("", 120), false);
    (g.x, g.y) = (-40_000, -40_000);
    g.sim.set_player(g.player_tile());
    assert!(g.nearest().is_none());
    feed(&mut g, "T");
    assert!(g.typing() && g.conv.is_none());
    assert_eq!(g.say.to, None);
}

#[test]
fn in_organic_play_a_person_offers_talk_first_and_a_keeper_still_trades() {
    let g = session(&options("", 360), false);
    assert!(g.typed_talk());
    let mut keepers = 0;
    for i in 0..g.player.0 {
        let p = PersonId(i);
        let offers = g.offers(Target::Person(p));
        assert_eq!(offers.first(), Some(&Offer::Talk), "{p:?} does not offer Talk first: {offers:?}");
        if g.is_keeper(p) {
            keepers += 1;
            assert!(offers.contains(&Offer::Trade), "{p:?} does not trade: {offers:?}");
        }
    }
    assert!(keepers > 0, "no keeper in the town to check");
}

#[test]
fn with_old_speech_t_opens_the_menu_talk_and_a_person_offers_talk() {
    let mut g = in_the_tavern();
    g.life.set_speech_mode(town::organic::SpeechMode::Old);
    assert!(!g.typed_talk());
    let near = someone_in_reach(&mut g);
    assert!(g.offers(Target::Person(near)).contains(&Offer::Talk), "a person offers the menu talk");
    feed(&mut g, "T");
    assert!(!g.typing(), "no typed line with old speech");
    assert!(g.conv.is_some() && crate::side::composer::talking(&g), "T opens the menu talk");
    assert_eq!(g.conv.as_ref().map(|c| c.who), Some(near));
}

#[test]
fn the_ring_says_talk_in_organic_play_and_with_old_speech() {
    let mut g = in_the_tavern();
    let near = someone_in_reach(&mut g);
    let t = Target::Person(near);
    assert!(crate::side::focus::offers(&g, t).contains(&('T', "Talk".to_string())), "{:?}", crate::side::focus::offers(&g, t));
    assert!(!crate::side::focus::offers(&g, t).iter().any(|(_, w)| w == "Chat"), "Chat is Talk now");
    g.life.set_speech_mode(town::organic::SpeechMode::Old);
    assert!(crate::side::focus::offers(&g, t).contains(&('T', "Talk".to_string())));
}

#[test]
fn the_options_choose_the_world_and_the_line() {
    let args = |s: &str| s.split_whitespace().map(str::to_string).collect::<Vec<_>>();
    let o = parse_options(&args("--living on --scenario road"));
    assert_eq!((o.living, o.road, o.scenario.clone()), (Some(true), true, None));
    let o = parse_options(&args("--scenario town --living off"));
    assert_eq!((o.living, o.road), (Some(false), false));
    let o = parse_options(&args(""));
    assert_eq!((o.living, o.road), (None, false));
    let o = parse_options(&args("--demo evening --scenario choose:Bread"));
    assert_eq!(o.scenario.as_deref(), Some("choose:Bread"));
}

#[test]
fn examining_the_tavern_table_lists_what_is_on_it_and_never_the_notebooks_owner() {
    let mut g = in_the_tavern();
    let room = g.room.clone().unwrap();
    let tables: Vec<_> = room.things.iter().filter(|t| t.0 == Furn::Table).map(|t| t.1).collect();
    assert!(!tables.is_empty());
    let said: Vec<String> = tables.iter().filter_map(|&p| crate::side::say::look_at(&g, Furn::Table, p)).collect();
    assert!(said.iter().any(|s| s.contains("notebook")), "{said:?}");
    assert!(said.iter().any(|s| s.contains("bowl")), "{said:?}");
    // The things of a table are not asked for by a name.
    let owners: Vec<String> = g.sim.world().people.iter().flat_map(|p| p.name.split(' ').map(str::to_string).collect::<Vec<_>>()).collect();
    for s in &said {
        assert!(s.starts_with("On the table:") || s.starts_with("Nothing"), "{s}");
        for n in &owners {
            assert!(!s.contains(n.as_str()), "{s} names {n}");
        }
        assert!(!s.contains("owner") && !s.contains("belongs"), "{s}");
    }
    // E at a table, and a click on it, both put the list in the notices.
    let mut stood = None;
    for &at in &tables {
        for (dx, dy) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
            let p = world::Pos::new(at.x + dx, at.y + dy);
            if !room.walkable(p) || p == room.door_tile() {
                continue;
            }
            g.x = p.x * g.tile + g.tile / 2;
            g.y = p.y * g.tile + g.tile / 2;
            if g.target().is_none() && stood.is_none() {
                stood = Some(at);
            }
        }
    }
    let at = stood.expect("a place by a table with nobody in reach");
    for (dx, dy) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
        let p = world::Pos::new(at.x + dx, at.y + dy);
        g.x = p.x * g.tile + g.tile / 2;
        g.y = p.y * g.tile + g.tile / 2;
        if room.walkable(p) && g.target().is_none() {
            break;
        }
    }
    assert!(g.target().is_none());
    g.toast = None;
    feed(&mut g, "E");
    let (text, _) = g.toast.clone().expect("E at a table says what is on it");
    assert!(text.starts_with("On the table:") || text.starts_with("Nothing"), "{text}");
    g.toast = None;
    let v = g.screen.world;
    let (cx, cy) = g.camera();
    let (px, py) = (at.x * g.tile + g.tile / 2 - cx, at.y * g.tile + g.tile / 2 - cy);
    assert!(v.contains(px, py), "the table is out of the world part at {px},{py}");
    g.click(px, py);
    let (text, _) = g.toast.clone().expect("a click on a table says what is on it");
    assert!(text.starts_with("On the table:") || text.starts_with("Nothing"), "{text}");
    // The same words are in the thread as a seen line.
    assert!(g.lines.in_thread(Thread::Here).any(|l| l.source == Source::Saw && l.text.starts_with("On the table")));
}

#[test]
fn what_is_typed_is_perception_and_changes_no_terrain() {
    let run = |typed: bool| {
        let mut g = in_the_tavern();
        if typed {
            feed(&mut g, "Tab|type:build a road to the east|Z");
        }
        frames(&mut g, 60);
        g.life.living().unwrap().terrain.rev()
    };
    assert_eq!(run(true), run(false), "a typed line changed the terrain");
}

/// How many lines the player has said in the Here thread.
fn said(g: &Game) -> usize {
    thread(g).iter().filter(|l| l.0 == Source::Said).count()
}

#[test]
fn t_opens_the_box_enter_sends_one_line_and_closes_it() {
    let mut g = in_the_tavern();
    assert!(!g.typing());
    feed(&mut g, "T");
    assert!(g.typing() && g.focus.holder() == Holder::Composer);
    feed(&mut g, "type:Good day");
    assert_eq!(g.say.editor.text(), "Good day");
    feed(&mut g, "Z");
    assert_eq!(said(&g), 1, "one line is sent");
    assert!(!g.typing() && g.focus.holder() == Holder::World, "Enter closes the box");
    assert_eq!(g.say.editor.text(), "");
    // Closed, T opens it again and nothing else happens.
    feed(&mut g, "T");
    assert!(g.typing() && g.conv.is_none() && g.offer.is_none());
}

#[test]
fn esc_closes_the_box_and_drops_the_draft_unsent() {
    let mut g = in_the_tavern();
    let before = thread(&g).len();
    feed(&mut g, "T|type:never said");
    feed(&mut g, "X");
    assert!(!g.typing() && g.focus.holder() == Holder::World);
    assert_eq!(g.say.editor.text(), "", "the draft is dropped");
    frames(&mut g, 60);
    assert_eq!(said(&g), 0);
    assert!(thread(&g).iter().all(|l| l.2 != "never said"));
    assert!(thread(&g).len() >= before);
    // Opened again, the box is empty.
    feed(&mut g, "T");
    assert_eq!(g.say.editor.text(), "");
}

#[test]
fn movement_keys_type_while_the_box_is_open_and_walk_after_it_closes() {
    let mut g = in_the_tavern();
    feed(&mut g, "T");
    let at = (g.x, g.y);
    feed(&mut g, "W:20,A:20,S:20,D:20");
    assert_eq!((g.x, g.y), at, "typing walked the player");
    feed(&mut g, "X|W:20");
    assert_ne!((g.x, g.y), at, "the player does not walk after the box closed");
    // A key held when the box opens does not go on walking.
    let mut h = in_the_tavern();
    h.key(Key::WalkUp, true);
    feed(&mut h, "T");
    let at = (h.x, h.y);
    frames(&mut h, 30);
    assert_eq!((h.x, h.y), at);
}

#[test]
fn the_world_goes_on_while_the_box_is_open() {
    let mut g = in_the_tavern();
    feed(&mut g, "T|type:half a thought");
    assert!(g.typing() && !g.busy());
    let (t0, age) = (g.sim.now(), g.age);
    frames(&mut g, 120);
    assert!(g.sim.now() > t0, "game time stood still while typing");
    assert!(g.age > age);
    assert_eq!(g.say.editor.text(), "half a thought");
    assert_eq!(said(&g), 0, "an unsent draft is never speech");
}

#[test]
fn slash_commands_still_go_through_the_box_and_a_bad_one_stays_open() {
    let mut g = in_the_tavern();
    feed(&mut g, "T|type:/s hello there|Z");
    assert!(!g.typing());
    assert_eq!(said(&g), 1);
    assert!(thread(&g).iter().any(|l| l.0 == Source::Said && l.2.contains("hello there")));
    feed(&mut g, "T|type:/zz nope|Z");
    assert!(g.typing(), "a line that cannot go leaves the box open");
    assert_eq!(g.say.editor.text(), "/zz nope");
    assert_eq!(said(&g), 1);
}

#[test]
fn the_dock_is_a_row_of_the_chat_and_the_box_is_drawn_only_while_typing() {
    let mut g = in_the_tavern();
    for (w, h) in [(640, 480), (960, 540)] {
        g.screen = crate::screen::Screen::from_table_at(crate::screen::TABLE, w, h).unwrap();
        let d = g.screen.dock.unwrap();
        assert!((d.h - h * 15 / 100).abs() <= 1);
        let shot = |g: &Game| {
            let mut f = platform::Frame::new(w as usize, h as usize);
            present::palette::apply(&present::palette::PALETTES[0], &mut f);
            crate::side::draw(&mut f, g);
            f.pixels
        };
        g.say.line = false;
        let closed = shot(&g);
        g.open_line();
        g.say.editor.insert('x');
        let open = shot(&g);
        assert_ne!(closed, open, "{w}x{h}: the box shows while typing");
        // Nothing outside the box changed: the box is the open chat (`side::chat_rect`), over the foot of the world and the side.
        let boxed = crate::side::chat_rect(&g).expect("a dock");
        for y in 0..h {
            for x in 0..w {
                if !boxed.contains(x, y) {
                    assert_eq!(closed[(y * w + x) as usize], open[(y * w + x) as usize], "{w}x{h}: drawn at {x},{y}");
                }
            }
        }
        g.close_line();
        g.focus.give(Holder::World);
    }
}

#[test]
fn talk_opens_the_line_and_says_hello_first() {
    let mut g = in_the_tavern();
    let who = someone_in_reach(&mut g);
    assert_eq!(g.menu_rows(crate::pointer::Goal::Person(who))[0], (crate::pointer::Act::Chat, true), "Talk is the first row");
    assert_eq!(crate::pointer::Act::Chat.label(), "Talk");
    g.talk_to(who);
    assert!(g.say.line && g.say.to == Some(who), "the line is open to them");
    assert_eq!(g.say.history.last().map(String::as_str), Some("Hello."), "the greeting went out");
}

#[test]
fn a_second_talk_does_not_greet_again() {
    let mut g = in_the_tavern();
    let who = someone_in_reach(&mut g);
    g.talk_to(who);
    let n = g.say.history.len();
    g.talk_to(who);
    assert_eq!(g.say.history.len(), n, "a second Talk greeted again");
    assert!(g.say.line && g.say.to == Some(who));
}

/// `nearest()` and the partner rule read one distance (`close_by`): someone is nearest exactly when someone is close by.
#[test]
fn the_nearest_and_the_walked_up_to_share_one_distance() {
    let mut g = session(&options("", 120), false);
    for i in 0..g.player.0 {
        (g.x, g.y) = g.feet(PersonId(i));
        let close: Vec<PersonId> = (0..g.player.0).map(PersonId).filter(|&p| g.close_by(p).is_some()).collect();
        assert_eq!(g.nearest().is_some(), !close.is_empty());
        assert!(g.nearest().is_none_or(|n| close.contains(&n)));
    }
}
