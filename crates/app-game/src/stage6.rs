//! Scripted plays of stage 6, packet A3, without a window: doors that stop or
//! let in, running, who takes meat, plain words, and text that wraps.

use crate::game::{Game, Offer, Target};
use crate::Options;
use chronicle::{Kind, Log};
use kernel::PlaceId;
use platform::Key;
use world::items::Item;
use world::{Params, PlaceKind, Pos, Tile};

/// The demo town at a given hour of the first day.
fn at_hour(hour: u32) -> Game {
    let mut g = Game::new(&Params { seed: 1, size: 44, people: 16, ..Params::default() }, 32);
    g.sim.advance((hour - 6) * 3600);
    g
}

fn place(g: &Game, kind: PlaceKind) -> PlaceId {
    g.sim.world().places.iter().find(|p| p.kind == kind).expect("a place of the kind").id
}

/// Holds a key for some frames and lets it go.
fn hold(g: &mut Game, key: Key, frames: u32) {
    g.key(key, true);
    for _ in 0..frames {
        g.step();
    }
    g.key(key, false);
    g.step();
}

#[test]
fn walking_into_a_home_stops_in_front_of_it_and_z_offers_the_door() {
    let mut g = at_hour(12);
    let home = place(&g, PlaceKind::Home);
    let entry = g.sim.world().place(home).entry;
    g.place_player("home");
    hold(&mut g, Key::WalkUp, 90);
    assert!(g.room.is_none(), "a home is not entered by walking");
    assert_eq!(g.player_tile(), Pos::new(entry.x, entry.y + 1));
    assert!(!g.blocked(g.x, g.y));
    assert!(matches!(g.target(), Some(Target::Door(id)) if id == home));
    assert!(matches!(g.offers(Target::Door(home))[0], Offer::Intrude | Offer::Enter));
}

#[test]
fn walking_into_an_open_public_place_enters_it() {
    for (kind, hour) in [(PlaceKind::Store, 12), (PlaceKind::Tavern, 12), (PlaceKind::Shrine, 12)] {
        let mut g = at_hour(hour);
        let id = place(&g, kind);
        g.place_player(&format!("{kind:?}").to_lowercase());
        hold(&mut g, Key::WalkUp, 40);
        assert_eq!(g.room_place(), Some(id), "{kind:?}");
    }
}

#[test]
fn a_shut_public_place_stops_the_player_in_front() {
    let mut g = at_hour(8);
    g.place_player("tavern");
    hold(&mut g, Key::WalkUp, 60);
    assert!(g.room.is_none());
    assert!(matches!(g.target(), Some(Target::Door(_))));
}

#[test]
fn the_player_is_never_inside_a_wall_or_a_door_tile_outdoors() {
    for seed in 1..6 {
        let mut g = Game::new(&Params { seed, size: 44, people: 16, ..Params::default() }, 32);
        g.sim.advance(6 * 3600);
        let spots: Vec<Pos> = g.sim.world().places.iter().filter(|p| p.indoor).map(|p| p.entry).collect();
        for entry in spots {
            g.leave();
            let (x, y) = (entry.x * g.tile + g.tile / 2, (entry.y + 1) * g.tile + g.tile * 3 / 4);
            (g.x, g.y) = (x, y);
            for key in [Key::WalkUp, Key::WalkLeft, Key::WalkUp, Key::WalkRight, Key::WalkUp] {
                hold(&mut g, key, 25);
                if g.room.is_some() {
                    break;
                }
                let t = g.player_tile();
                assert!(g.sim.world().map.get(t) != Tile::Door && !matches!(g.sim.world().map.get(t), Tile::Wall | Tile::Roof), "seed {seed} at {t:?}");
            }
        }
    }
}

#[test]
fn running_doubles_the_walk_and_fast_time_does_not_change_it() {
    let mut g = at_hour(12);
    let walking = g.walk_speed();
    g.set_running(true);
    assert_eq!(g.walk_speed(), walking * 2);
    g.set_running(false);
    g.pace = 60;
    assert_eq!(g.walk_speed(), walking, "fast time (F4) speeds the world, not the walk");
    // On open ground the run covers twice the distance in the same frames.
    g.pace = 1;
    let start = (g.x, g.y);
    let far = |g: &mut Game, run: bool| {
        (g.x, g.y) = start;
        g.set_running(run);
        let key = [Key::WalkLeft, Key::WalkRight, Key::WalkUp, Key::WalkDown].into_iter().max_by_key(|&k| {
            (g.x, g.y) = start;
            hold(g, k, 6);
            (g.x - start.0).abs() + (g.y - start.1).abs()
        }).unwrap();
        (g.x, g.y) = start;
        hold(g, key, 6);
        g.set_running(false);
        (g.x - start.0).abs() + (g.y - start.1).abs()
    };
    let (slow, quick) = (far(&mut g, false), far(&mut g, true));
    assert!(slow > 0 && quick >= slow * 2 - 2, "{slow} {quick}");
}

/// A meat-carrying player at the door of a kind of place.
fn with_meat(hour: u32, at: &str) -> Game {
    let mut g = at_hour(hour);
    g.soc.goods[g.player.index()].add(Item::Meat, 2);
    g.place_player(at);
    g
}

#[test]
fn meat_is_left_only_at_the_store_or_given_to_a_person() {
    let mut g = with_meat(12, "tavern");
    let tavern = place(&g, PlaceKind::Tavern);
    let offers = g.offers(Target::Door(tavern));
    assert!(!offers.contains(&Offer::Stores) && !offers.contains(&Offer::Give), "{offers:?}");
    assert!(!g.store_meat(tavern), "a tavern is no store");
    assert_eq!(g.soc.goods[g.player.index()].count(Item::Meat), 2);
    // Inside the tavern its keeper takes a cut, and the stores are not offered.
    g.enter(tavern);
    let keeper = g.inside(tavern)[0];
    assert!(!g.offers(Target::Person(keeper)).contains(&Offer::Stores));
    // Against the counter, two tiles from the keeper behind it: the check's reach passes over a
    // counter (fault W6), so a cut is offered there.
    let front = Pos::new(2, 3);
    assert!(g.standable(front));
    assert_eq!(g.tile_of(keeper), Pos::new(2, 1), "the keeper's spot behind the counter");
    g.x = front.x * g.tile + g.tile / 2;
    g.y = front.y * g.tile + g.tile * 3 / 4;
    assert!(g.offers(Target::Person(keeper)).contains(&Offer::Give));
    // At the store with its keeper, the stores are offered; from the street away from it, nothing is.
    let mut s = with_meat(12, "store");
    let store = place(&s, PlaceKind::Store);
    assert!(s.offers(Target::Store(store)).contains(&Offer::Stores));
    s.enter(store);
    let keeper = s.inside(store).into_iter().find(|&p| s.sim.world().person(p).work == store).expect("the store's keeper");
    assert!(s.offers(Target::Person(keeper)).contains(&Offer::Stores));
    s.leave();
    (s.x, s.y) = (s.tile, s.tile);
    assert!(!s.store_meat(store), "from afar the store takes nothing");
}

#[test]
fn a_door_that_is_not_a_store_cannot_take_meat_by_the_menu_either() {
    let mut g = with_meat(12, "shrine");
    let shrine = place(&g, PlaceKind::Shrine);
    g.offer = Some(crate::game::OfferMenu { target: Target::Door(shrine), cursor: 0 });
    g.key(Key::Down, true);
    g.key(Key::Confirm, true);
    assert_eq!(g.soc.goods[g.player.index()].count(Item::Meat), 2);
}

/// The text of every line of the game's own words that a player can read.
const SOURCES: [&str; 44] = [
    include_str!("view.rs"),
    include_str!("game.rs"),
    include_str!("book.rs"),
    include_str!("beasts.rs"),
    include_str!("board.rs"),
    include_str!("converse.rs"),
    include_str!("room.rs"),
    include_str!("side/composer.rs"),
    include_str!("view/bands.rs"),
    include_str!("view/camera.rs"),
    include_str!("view/layers.rs"),
    include_str!("view/lighting.rs"),
    include_str!("view/signs.rs"),
    include_str!("view/tests.rs"),
    include_str!("game/keys.rs"),
    include_str!("game/organic_talk.rs"),
    include_str!("game/query.rs"),
    include_str!("game/stepping.rs"),
    include_str!("game/stranger.rs"),
    include_str!("game/tests.rs"),
    include_str!("game/walking.rs"),
    include_str!("converse/claim_tests.rs"),
    include_str!("converse/live.rs"),
    include_str!("converse/menu.rs"),
    include_str!("side/composer/tests.rs"),
    include_str!("converse/names.rs"),
    include_str!("game/combat_tests.rs"),
    include_str!("view/compose.rs"),
    include_str!("view/cover.rs"),
    include_str!("view/ground_cache.rs"),
    include_str!("view/lightmap.rs"),
    include_str!("view/lights.rs"),
    include_str!("view/outdoor.rs"),
    include_str!("view/props.rs"),
    include_str!("view/room.rs"),
    include_str!("view/room_light.rs"),
    include_str!("view/scene.rs"),
    include_str!("view/shadows.rs"),
    include_str!("view/shadows/lamps.rs"),
    include_str!("view/sources.rs"),
    include_str!("view/sprites.rs"),
    include_str!("view/trees.rs"),
    include_str!("view/water.rs"),
    include_str!("view/weather.rs"),
];

/// The files of `SOURCES`, relative to `src`, in the same order.
const SOURCE_PATHS: [&str; 44] = [
    "view.rs",
    "game.rs",
    "book.rs",
    "beasts.rs",
    "board.rs",
    "converse.rs",
    "room.rs",
    "side/composer.rs",
    "view/bands.rs",
    "view/camera.rs",
    "view/layers.rs",
    "view/lighting.rs",
    "view/signs.rs",
    "view/tests.rs",
    "game/keys.rs",
    "game/organic_talk.rs",
    "game/query.rs",
    "game/stepping.rs",
    "game/stranger.rs",
    "game/tests.rs",
    "game/walking.rs",
    "converse/claim_tests.rs",
    "converse/live.rs",
    "converse/menu.rs",
    "side/composer/tests.rs",
    "converse/names.rs",
    "game/combat_tests.rs",
    "view/compose.rs",
    "view/cover.rs",
    "view/ground_cache.rs",
    "view/lightmap.rs",
    "view/lights.rs",
    "view/outdoor.rs",
    "view/props.rs",
    "view/room.rs",
    "view/room_light.rs",
    "view/scene.rs",
    "view/shadows.rs",
    "view/shadows/lamps.rs",
    "view/sources.rs",
    "view/sprites.rs",
    "view/trees.rs",
    "view/water.rs",
    "view/weather.rs",
];

/// Every `.rs` file in a folder, at any depth, as a `/` separated path relative to `src` (none when the folder is absent).
fn rs_files_below(folder: &std::path::Path, src: &std::path::Path) -> Vec<String> {
    let mut found = Vec::new();
    let mut todo = vec![folder.to_path_buf()];
    while let Some(dir) = todo.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                todo.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                found.push(path.strip_prefix(src).map(|r| r.to_string_lossy().replace('\\', "/")).unwrap_or_default());
            }
        }
    }
    found.sort();
    found
}

/// A source that is split into a folder of submodules must list those submodules too, or the
/// check of the words on screen quietly stops reading them.
#[test]
fn the_listed_sources_cover_their_submodules() {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    assert_eq!(SOURCES.len(), SOURCE_PATHS.len());
    for (path, text) in SOURCE_PATHS.iter().zip(SOURCES) {
        let file = src.join(path);
        let on_disk = std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
        assert_eq!(on_disk.replace("\r\n", "\n"), text.replace("\r\n", "\n"), "{path} is not the text that SOURCES holds");
        let mut submodules = rs_files_below(&file.with_extension(""), &src);
        submodules.retain(|relative| !SOURCE_PATHS.contains(&relative.as_str()));
        assert!(submodules.is_empty(), "{path} has submodules that SOURCES does not list: {submodules:?}");
    }
}

#[test]
fn the_words_standing_and_office_are_not_on_screen() {
    for source in SOURCES {
        for line in source.lines().filter(|l| !l.trim_start().starts_with("//") && l.contains('"')) {
            let quoted: String = line.split('"').skip(1).step_by(2).collect::<Vec<_>>().join(" ").to_lowercase();
            // The test's own list of words is not text on screen.
            if line.contains("quoted") || line.contains("include_str") {
                continue;
            }
            assert!(!quoted.contains("standing") && !quoted.contains("office"), "{line}");
        }
    }
}

#[test]
fn a_talk_with_long_words_draws_and_leaves_the_words_whole() {
    let long = "I have heard it said that the miller, the baker and the smith all saw the boar by the north field before dawn, and that none of them dared to say so aloud until the warden asked them plainly.";
    let mut g = at_hour(12);
    let who = (0..g.player.0).map(kernel::PersonId).find(|&p| g.sim.bodies()[p.index()].inside.is_none()).unwrap();
    g.begin_talk(who);
    if let Some(c) = g.conv.as_mut() {
        c.line = long.repeat(2);
        c.said = long.to_string();
    }
    let mut frame = crate::screen::test_frame();
    crate::view::game(&mut present::canvas::Canvas::new(&mut frame), &g);
    crate::side::draw(&mut frame, &g);
    assert_eq!(g.conv.as_ref().unwrap().said, long);
}

#[test]
fn a_long_bubble_grows_instead_of_being_cut() {
    let long = "I cannot say what I saw by the river, but I know it was neither the miller nor the baker, and I would swear it before the warden if I were asked.";
    let mut frame = crate::screen::test_frame();
    let mut c = present::canvas::Canvas::new(&mut frame);
    let (_, _, w, h) = present::ui::bubble_rect(&c, 320, 300, long);
    assert!(h > 3 * 10 + 8, "{h}");
    assert!(w <= 200);
    present::ui::bubble(&mut c, 320, 300, long);
}

#[test]
fn a_walk_through_a_door_is_in_the_chronicle_and_the_same_keys_give_the_same_file() {
    let play = || {
        let o = Options {
            seed: 1, scale: 2, tile: 32, frames: 0, palette: 0, shot: None, size: 44, people: 16, warp: 0, mute: true, dev: false,
            keys: String::new(), board: crate::board::DEFAULT_SIZE, at: String::new(), record: None, log: None, no_log: false, demo: None, group_conversations: false, scenario: None, no_trial: false, living: None, road: false,
        };
        let mut g = crate::session_old(&o, true);
        crate::feed(&mut g, "@store|Shift+W:60,X,S:10,W:40");
        g.journal.lines_from(0).join("\n")
    };
    let (a, b) = (play(), play());
    assert_eq!(a, b);
    let log = Log::read(&a).expect("a chronicle");
    let went = log.events().iter().find(|e| e.kind == Kind::Go && e.text.starts_with("you in:p")).expect("a way in");
    let causes = log.causes_of(went.id);
    assert!(causes.iter().any(|&c| log.events().iter().any(|e| e.id == c && e.kind == Kind::Key && e.text.starts_with("W"))), "{causes:?}");
    assert!(log.events().iter().any(|e| e.kind == Kind::Key && e.text.starts_with("Shift down")));
    assert!(log.check().is_empty(), "{:?}", log.check());
}

/// Writes pictures of the wrapped text to `target-P/shots`, to be looked at:
/// `cargo test -p app-game pictures -- --ignored`.
#[test]
#[ignore = "writes pictures for a person to look at"]
fn pictures() {
    let long = "I have heard it said that the miller, the baker and the smith all saw the boar by the north field before dawn, and that none of them dared to say so aloud until the warden asked them plainly.";
    let mut g = at_hour(12);
    let who = (0..g.player.0).map(kernel::PersonId).find(|&p| g.sim.bodies()[p.index()].inside.is_none()).unwrap();
    g.begin_talk(who);
    if let Some(c) = g.conv.as_mut() {
        c.line = long.to_string();
        c.said = format!("You: {long}");
        c.overheard = vec![who];
    }
    let save = |g: &Game, name: &str| {
        let mut frame = crate::screen::test_frame();
        present::palette::apply(&present::palette::PALETTES[0], &mut frame);
        crate::view::game(&mut present::canvas::Canvas::new(&mut frame), g);
        std::fs::write(format!("../../target-P/shots/{name}.bmp"), crate::shot::bmp(&frame)).unwrap();
    };
    save(&g, "wrapped-talk");
    let mut h = at_hour(12);
    h.overlay = true;
    h.bubbles.push(crate::game::Bubble { who, text: long.to_string(), until: u64::MAX });
    let (x, y) = h.feet(who);
    (h.x, h.y) = (x, y + 20);
    save(&h, "wrapped-bubble");
}

// ---- packet B: knowing less in play ----

mod knowing_less {
    use know::fx::GistForms;
    use crate::game::Game;
    use chronicle::{Kind, Log};
    use kernel::{PersonId, Unit};
    use world::social::deed;
    use know::fx::Belief;
    use world::{Attribute, Evidence, Gist, Params, Who, Stuff};

    fn journaled() -> Game {
        let o = crate::Options {
            seed: 1, scale: 2, tile: 32, frames: 0, palette: 0, shot: None, size: 44, people: 16, warp: 0, mute: true, dev: false,
            keys: String::new(), board: crate::board::DEFAULT_SIZE, at: String::new(), record: None, log: None, no_log: false, demo: None, group_conversations: false, scenario: None, no_trial: false, living: None, road: false,
        };
        crate::session_old(&o, true)
    }

    fn log_of(g: &Game) -> Log {
        Log::read(&g.journal.lines_from(0).join("\n")).expect("a chronicle")
    }

    /// A beating of `to` by person 1 at the first place, today.
    fn beating(g: &Game, to: u32) -> Gist {
        deed("Attack", PersonId(1), Who::Person(PersonId(to)), Stuff::None, g.sim.world().places[0].id, g.sim.now().day() as u32)
    }

    fn holds_as(g: &Game, how: Evidence, f: Gist) -> Belief {
        Belief { claim: f, confidence: Unit::from_percent(80), evidence: how, teller: None, via: None, hops: 0, acquired: g.sim.now(), worn: 0 }
    }

    #[test]
    fn news_from_a_dull_teller_is_now_and_then_worn_down_and_the_chronicle_shows_it_as_told() {
        let mut g = journaled();
        g.sim.advance(600);
        let teller = PersonId(0);
        g.soc.people[0].sheet.attributes[Attribute::Wits as usize] = 0;
        let news = beating(&g, 2);
        let b = holds_as(&g, Evidence::Witnessed, news);
        g.soc.minds.learn(teller, b);
        let (mut whole, mut worn) = (0, 0);
        for l in 3..g.player.0 {
            let told = g.pass_on(teller, PersonId(l), None).expect("news passed on");
            assert!(news.covers(&told) && news.specificity() - told.specificity() <= 1, "{}", told.spell());
            if told == news {
                whole += 1;
            } else {
                worn += 1;
                let line = format!("tell plain {}", g.said(&told));
                assert!(log_of(&g).events().iter().any(|e| e.kind == Kind::Move && e.text.contains(&line)), "{line}");
            }
        }
        assert!(whole > 0 && worn > 0, "{whole} {worn}");
    }

    #[test]
    fn the_player_sees_all_from_near_and_less_from_the_edge_of_sight() {
        let mut g = Game::new(&Params { seed: 1, size: 44, people: 16, ..Params::default() }, 32);
        g.sim.advance(6 * 3600);
        let near = beating(&g, 2);
        g.witness(near, 1, None);
        assert_eq!(g.soc.minds.holds(g.player, &near).map(|b| b.claim), Some(near));
        let mut less = 0;
        for to in 3..g.player.0 {
            g.sim.advance(60);
            let far = beating(&g, to);
            g.witness(far, 30, None);
            let held = g.soc.minds.beliefs(g.player).iter().find(|b| far.covers(&b.claim) && b.claim != near).map(|b| b.claim);
            if held.is_some_and(|h| h != far) {
                less += 1;
            }
        }
        assert!(less > 0, "the edge of sight never blurred");
    }

    #[test]
    fn memories_blur_in_play_by_the_same_rule_for_everyone_and_are_written_as_faded() {
        let mut g = journaled();
        let heard = beating(&g, 2);
        // Hearsay of a stranger to them: what concerns one's kin wears far more slowly.
        let other = (3..g.player.0).map(PersonId).find(|&p| !g.soc.minds.concerns(p, &heard)).expect("someone not of their kin");
        for who in [other, g.player] {
            let b = holds_as(&g, Evidence::Told, heard);
            g.soc.minds.learn(who, b);
        }
        g.sim.advance(6 * 86_400);
        g.morning();
        for who in [other, g.player] {
            let held = g.soc.minds.beliefs(who).iter().find(|b| heard.covers(&b.claim)).map(|b| b.claim).expect("still held");
            assert!(held.specificity() < heard.specificity(), "{}", held.spell());
        }
        assert!(log_of(&g).events().iter().any(|e| e.kind == Kind::Faded && e.text.starts_with("you ") && e.text.contains("was:attack(")));
        g.sim.advance(7 * 86_400);
        g.morning();
        assert!(!g.soc.minds.beliefs(g.player).iter().any(|b| heard.covers(&b.claim)), "forgotten after twelve days");
    }
}
