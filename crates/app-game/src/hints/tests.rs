use super::*;
use crate::game::Offer;
use kernel::PersonId;
use world::items::Item;
use world::Params;

fn noon() -> Game {
    let mut g = start();
    // The opening card is not what these tests are about.
    g.teach.shown.push(First::Purse);
    g
}

fn start() -> Game {
    let mut g = Game::new(&Params { seed: 1, size: 44, people: 16, ..Params::default() });
    g.sim.advance(6 * 3600);
    g.screen = crate::screen::Screen::from_table(crate::screen::TABLE).unwrap();
    g
}

fn hint_lines(g: &Game) -> Vec<String> {
    g.lines.in_thread(Thread::Hints).map(|l| l.text.clone()).collect()
}

fn in_the_ring(g: &mut Game) -> PersonId {
    for i in 0..g.player.0 {
        let who = PersonId(i);
        if g.sim.bodies()[who.index()].inside().is_some() {
            continue;
        }
        g.stand_where(who);
        if g.target() == Some(Target::Person(who)) {
            return who;
        }
    }
    panic!("nobody outdoors can be put in the ring");
}

#[test]
fn every_first_has_one_card_and_fires_once() {
    let all = [
        First::Purse, First::Target, First::Person, First::GreyBubble, First::Board, First::BoardRead, First::Talk, First::Shop,
        First::Bought, First::Name, First::Night, First::Hurt, First::Request, First::JournalEntry,
    ];
    assert_eq!(CARDS.len(), all.len());
    for f in all {
        assert_eq!(CARDS.iter().filter(|c| c.first == f).count(), 1, "{f:?}");
        let mut t = Teach::default();
        assert_eq!(t.fire(f).map(|c| c.first), Some(f));
        assert!(t.fire(f).is_none(), "{f:?} fired twice");
        for _ in 0..pane::hints::CARD_FRAMES {
            t.tick();
        }
        assert!(t.card().is_none());
        assert!(t.fire(f).is_none(), "{f:?} fired again after its card went");
    }
}

#[test]
fn a_second_card_waits_for_the_first_and_both_are_returned() {
    let mut t = Teach::default();
    assert!(t.fire(First::Board).is_some());
    assert!(t.fire(First::Night).is_some());
    assert_eq!(t.card().unwrap().first, First::Board);
    for _ in 0..pane::hints::CARD_FRAMES {
        t.tick();
    }
    assert_eq!(t.card().unwrap().first, First::Night);
}

#[test]
fn a_person_in_reach_fires_one_card_and_one_line_in_the_hints_thread() {
    let mut g = noon();
    in_the_ring(&mut g);
    check(&mut g);
    assert_eq!(g.teach.card().map(|c| c.first), Some(First::Person));
    assert_eq!(hint_lines(&g), [card_of(First::Person).text]);
    let line = g.lines.in_thread(Thread::Hints).next().unwrap();
    assert_eq!(line.source, Source::Hint);
    for _ in 0..5 {
        check(&mut g);
    }
    assert_eq!(hint_lines(&g).len(), 1, "once");
}

#[test]
fn the_changes_fire_their_cards_once_each() {
    let mut g = noon();
    check(&mut g);
    let me = g.player;
    // Hurt.
    g.soc.health[me.index()] -= 10;
    check(&mut g);
    // Name learnt.
    g.known.introduce(PersonId(0), crate::known::How::Greeted, 0);
    check(&mut g);
    // Bought: an item more and coins fewer.
    g.soc.goods[me.index()].coins += 5;
    check(&mut g);
    g.soc.goods[me.index()].coins -= 5;
    g.soc.goods[me.index()].counts[0] += 1;
    check(&mut g);
    // A board read.
    g.reading = Some(0);
    check(&mut g);
    g.reading = None;
    for _ in 0..3 {
        check(&mut g);
    }
    let mut lines = hint_lines(&g);
    // Night; the lines of an earlier day are folded away, so they are read first.
    g.sim.advance(15 * 3600);
    check(&mut g);
    for _ in 0..3 {
        check(&mut g);
    }
    lines.extend(hint_lines(&g));
    for first in [First::Hurt, First::Name, First::Bought, First::BoardRead, First::Night] {
        assert_eq!(lines.iter().filter(|l| *l == card_of(first).text).count(), 1, "{first:?}: {lines:?}");
    }
}

#[test]
fn a_talk_and_a_shop_each_fire_their_card() {
    let mut g = noon();
    let who = in_the_ring(&mut g);
    g.begin_talk(who);
    check(&mut g);
    assert!(hint_lines(&g).iter().any(|l| l == card_of(First::Talk).text));
    g.conv = None;
    g.begin_trade(who);
    check(&mut g);
    assert!(hint_lines(&g).iter().any(|l| l == card_of(First::Shop).text));
}

#[test]
fn with_hints_off_nothing_fires_nothing_is_drawn_and_the_hash_is_the_same() {
    let mut on = noon();
    let mut off = noon();
    off.key(platform::Key::Hints, true);
    off.key(platform::Key::Hints, false);
    assert!(!off.hints_on && on.hints_on);
    in_the_ring(&mut on);
    in_the_ring(&mut off);
    for _ in 0..40 {
        on.step();
        off.step();
    }
    assert!(!hint_lines(&on).is_empty());
    assert!(hint_lines(&off).is_empty());
    assert!(off.teach.card().is_none());
    assert_eq!(on.hash(), off.hash());
    // Nothing of the hints is drawn inside the world.
    let mut frame = crate::screen::test_frame();
    present::palette::apply(&present::palette::PALETTES[0], &mut frame);
    frame.pixels.fill(250);
    draw(&mut frame, &off, &[('T', "Talk".to_string())]);
    assert!(frame.pixels.iter().all(|&p| p == 250));
    assert!(pulses(&off).is_empty());
    // Switched on again, the strip is back.
    off.key(platform::Key::Hints, true);
    draw(&mut frame, &off, &[]);
    assert!(frame.pixels.iter().any(|&p| p != 250));
    // And it stays in the foot of the world, above which only a card and a prompt may draw.
    let mut frame = crate::screen::test_frame();
    present::palette::apply(&present::palette::PALETTES[0], &mut frame);
    frame.pixels.fill(250);
    let v = off.screen.world;
    draw(&mut frame, &off, &[]);
    let w = frame.w as i32;
    for y in 0..v.y + v.h - STRIP_H {
        for x in 0..w {
            assert_eq!(frame.pixels[(y * w + x) as usize], 250, "drew at {x},{y}");
        }
    }
}

#[test]
fn the_strip_wraps_to_two_rows_and_drops_no_key_at_four_world_widths() {
    let font = Font::proportional();
    let mut g = noon();
    in_the_ring(&mut g);
    let all = strip_pairs(&g);
    assert_eq!(all.last(), Some(&("H", "hints")));
    for w in [384, 576, 768, 1152] {
        let fit = fit_strip(&font, &all, w);
        assert_eq!(fit, all, "w {w}");
        assert!(strip_rows(&font, &fit, w) <= MAX_ROWS, "w {w}");
    }
    assert_eq!(strip_rows(&font, &all, 1152), 1);
    assert_eq!(strip_rows(&font, &all, 384), 2);
    // A world too narrow even for two rows drops whole pairs, keeping H last.
    let fit = fit_strip(&font, &all, 120);
    assert!(fit.len() < all.len() && fit.last() == Some(&("H", "hints")) && fit[0] == all[0]);
}

#[test]
fn the_longest_strip_fits_one_row_at_the_two_frame_sizes() {
    for (w, h) in [(640, 480), (960, 540)] {
        let mut g = noon();
        g.screen = crate::screen::Screen::from_table_at(crate::screen::TABLE, w, h).unwrap();
        in_the_ring(&mut g);
        assert!(g.nearest().is_some());
        let pairs = strip_pairs(&g);
        assert!(pairs.iter().any(|p| p.0 == "E") && pairs.iter().any(|p| p.0 == "T"));
        let fit = fit_strip(&Font::proportional(), &pairs, g.screen.world.w);
        assert_eq!(fit, pairs);
        assert!(strip_rows(&Font::proportional(), &fit, g.screen.world.w) <= MAX_ROWS);
        // Drawn, it keeps to the last row and shows no mark that keys were left out.
        let mut frame = platform::Frame::new(w as usize, h as usize);
        present::palette::apply(&present::palette::PALETTES[0], &mut frame);
        frame.pixels.fill(250);
        draw(&mut frame, &g, &[]);
        let v = g.screen.world;
        for y in v.y..v.y + v.h - strip_height(&g) {
            for x in 0..w {
                assert_eq!(frame.pixels[(y * w + x) as usize], 250, "{w}x{h}: drew at {x},{y}");
            }
        }
    }
}

#[test]
fn a_card_is_held_while_offers_are_open_and_keeps_its_frames() {
    let mut g = noon();
    in_the_ring(&mut g);
    check(&mut g);
    let card = g.teach.card.expect("a card is up");
    g.offer = Some(crate::game::OfferMenu { target: g.target().unwrap(), cursor: 0 });
    assert!(held(&g));
    for _ in 0..10 {
        check(&mut g);
    }
    assert_eq!(g.teach.card, Some(card), "frames are not counted while held");
    // Nothing but the strip is drawn: no card above it.
    let mut frame = crate::screen::test_frame();
    present::palette::apply(&present::palette::PALETTES[0], &mut frame);
    frame.pixels.fill(250);
    draw(&mut frame, &g, &[]);
    let v = g.screen.world;
    let w = frame.w as i32;
    for y in 0..v.y + v.h - STRIP_H {
        for x in 0..w {
            assert_eq!(frame.pixels[(y * w + x) as usize], 250, "drew at {x},{y}");
        }
    }
    g.offer = None;
    assert!(!held(&g));
    check(&mut g);
    assert_ne!(g.teach.card, Some(card));
}

#[test]
fn the_strip_names_only_keys_that_work() {
    let mut g = noon();
    // Nobody and nothing in reach: no E, no T.
    g.stand_on(world::Pos::new(0, 0));
    let keys = |g: &Game| strip_pairs(g).into_iter().map(|p| p.0).collect::<Vec<_>>();
    if g.target().is_none() {
        assert!(!keys(&g).contains(&"E") && !keys(&g).contains(&"T"));
    }
    in_the_ring(&mut g);
    assert!(keys(&g).contains(&"E") && keys(&g).contains(&"T"));
    g.offer = Some(crate::game::OfferMenu { target: g.target().unwrap(), cursor: 0 });
    assert_eq!(keys(&g), ["Arrows", "E", "Esc", "H"]);
    assert_eq!(strip_pairs(&g).last(), Some(&("H", "hints")));
}

#[test]
fn in_a_talk_the_strip_shows_the_composers_keys_and_no_card_is_about_the_stranger() {
    let mut g = noon();
    in_the_ring(&mut g);
    check(&mut g);
    assert_eq!(g.teach.card().map(|c| c.first), Some(First::Person));
    g.key(platform::Key::Talk, true);
    g.key(platform::Key::Talk, false);
    assert!(g.conv.is_some(), "T opened a talk");
    check(&mut g);
    assert_ne!(g.teach.card().map(|c| c.first), Some(First::Person), "the card about the stranger is dropped");
    for _ in 0..pane::hints::CARD_FRAMES * 3 {
        check(&mut g);
        assert!(g.teach.card().is_none_or(|c| !matches!(c.first, First::Person | First::Target)));
    }
    let mut want = crate::side::composer::KEYS.to_vec();
    want.push(("H", "hints"));
    assert_eq!(strip_pairs(&g), want);
    // The chat borrows the keys with Tab, and the strip says so.
    g.key(platform::Key::Menu, true);
    assert_eq!(strip_pairs(&g)[0], crate::side::composer::CHAT_KEYS[0]);
}

#[test]
fn a_window_footer_and_the_strip_name_the_same_keys() {
    let mut g = noon();
    g.place_player("board");
    crate::feed(&mut g, "Z,Z");
    let kind = crate::windows::state(&g).expect("the board's window");
    let pairs = crate::windows::keys(&g, kind);
    assert_eq!(strip_pairs(&g)[..pairs.len()], pairs[..]);
    for (k, _) in &pairs {
        assert!(!matches!(*k, "Z" | "X"), "an old key: {k}");
    }
}

/// The noon game with the living world on and organic speech: organic normal play.
fn organic_noon() -> Game {
    let mut g = noon();
    g.enable_living();
    g.life.set_speech_mode(town::organic::SpeechMode::Organic);
    g
}

#[test]
fn in_organic_play_the_strip_always_says_t_say_and_the_stranger_card_says_e_talk() {
    let mut g = organic_noon();
    assert!(g.typed_talk());
    g.stand_on(world::Pos::new(-1000, -1000));
    assert!(g.nearest().is_none());
    assert!(strip_pairs(&g).contains(&("T", "say")), "{:?}", strip_pairs(&g));
    assert!(!strip_pairs(&g).contains(&("T", "talk")));
    in_the_ring(&mut g);
    check(&mut g);
    assert_eq!(g.teach.card().map(|c| c.text), Some("You have not met this person. Press E to talk."));
    assert_eq!(card_of(First::Person).text, "You have not met this person. Press E to talk.");
}

#[test]
fn the_strip_says_e_talk_and_t_say() {
    let mut g = organic_noon();
    let who = in_the_ring(&mut g);
    let pairs = strip_pairs(&g);
    assert!(pairs.contains(&("E", "talk")) && pairs.contains(&("T", "say")), "{pairs:?}");
    // With the line open to a keeper the strip names the commands.
    let keeper = (0..g.player.0).map(PersonId).find(|&p| g.offers(Target::Person(p)).contains(&Offer::Trade)).unwrap_or(who);
    g.stand_where(keeper);
    g.open_line_to(keeper);
    assert_eq!(strip_pairs(&g).contains(&("/trade", "trade")), g.offers(Target::Person(keeper)).contains(&Offer::Trade));
}

#[test]
fn with_old_speech_the_strip_says_t_talk_only_in_reach() {
    let mut g = noon();
    assert!(!g.typed_talk());
    g.stand_on(world::Pos::new(-1000, -1000));
    assert!(!strip_pairs(&g).contains(&("T", "talk")));
    in_the_ring(&mut g);
    assert!(strip_pairs(&g).contains(&("T", "talk")));
    assert!(!strip_pairs(&g).contains(&("T", "say")));
}

#[test]
fn the_typed_line_shows_its_card_once_and_the_person_card_goes() {
    let mut g = organic_noon();
    in_the_ring(&mut g);
    check(&mut g);
    assert_eq!(g.teach.card().map(|c| c.first), Some(First::Person));
    g.open_line();
    check(&mut g);
    assert!(hint_lines(&g).iter().any(|l| l == card_of(First::Talk).text), "{:?}", hint_lines(&g));
    assert_ne!(g.teach.card().map(|c| c.first), Some(First::Person));
    assert_eq!(card_of(First::Talk).text, "Type a line and press Enter to say it. Esc folds the chat.");
}

#[test]
fn a_card_moves_aside_from_a_bubble_and_stays_top_left_when_nothing_is_there() {
    let r = Rect::new(0, 0, 576, 300);
    assert_eq!(card_place(r, 150, 40, &[]), (8, 8));
    // A bubble over the top left moves the card to the top right, then the foot.
    let bubble = (10, 10, 120, 40);
    assert_eq!(card_place(r, 150, 40, &[bubble]), (576 - 150 - 8, 8));
    let right = (500, 20, 60, 30);
    assert_eq!(card_place(r, 150, 40, &[bubble, right]), (8, 300 - 40 - 8));
    let foot = (20, 260, 100, 30);
    assert_eq!(card_place(r, 150, 40, &[bubble, right, foot]), (576 - 150 - 8, 300 - 40 - 8));
    // Every corner taken: the top left, as before.
    let all = [bubble, right, foot, (500, 260, 60, 30)];
    assert_eq!(card_place(r, 150, 40, &all), (8, 8));
}

// ---- packet 3G6: the starting coins and loaf have a purpose ----

/// The keeper of the inn's counter.
fn inn_keeper(g: &Game) -> PersonId {
    let inn = g.sim.world().places.iter().position(|p| p.kind == world::PlaceKind::Tavern).expect("an inn");
    (0..g.player.0).map(PersonId).find(|&p| g.sim.world().person(p).work.index() == inn).expect("the inn's keeper")
}

#[test]
fn the_first_hint_names_the_purchase_and_the_gift() {
    let mut g = start();
    check(&mut g);
    let first = g.teach.card().expect("a first card").text;
    assert!(first.contains("40 coins") && first.contains("loaf") && first.contains("counter") && first.contains("hungry"), "{first}");
    assert!(hint_lines(&g).iter().any(|l| l == first));
    // Once.
    let n = hint_lines(&g).len();
    check(&mut g);
    assert_eq!(hint_lines(&g).iter().filter(|l| l.as_str() == first).count(), 1);
    assert!(hint_lines(&g).len() >= n);
}

#[test]
fn a_first_purchase_is_possible_in_the_first_minutes() {
    let mut g = Game::new(&Params { seed: 1, size: 44, people: 16, ..Params::default() });
    g.sim.advance(10 * 60);
    let keeper = inn_keeper(&g);
    g.begin_trade(keeper);
    let deal = g.deal_for(keeper, Item::Bread, false);
    assert!(deal.coins <= 40);
    assert!(g.make_offer(deal, talk::Tone::Plain));
    assert_eq!(g.soc.goods[g.player.index()].coins, 40 - deal.coins);
    assert_eq!(g.soc.goods[g.player.index()].count(Item::Bread), 2);
}

#[test]
fn a_first_gift_is_welcomed() {
    let mut g = noon();
    let who = in_the_ring(&mut g);
    assert!(g.offers(Target::Person(who)).contains(&Offer::GiveBread));
    assert_eq!(Offer::GiveBread.label(), "Give a loaf of bread");
    assert!(g.give_bread(who));
    assert_eq!(g.soc.goods[g.player.index()].count(Item::Bread), 0);
    assert!(!g.offers(Target::Person(who)).contains(&Offer::GiveBread), "nothing left to give");
    assert!(g.lines.today().iter().any(|l| l.text.starts_with("Thank you")), "{:?}", g.lines.today().iter().map(|l| &l.text).collect::<Vec<_>>());
    assert!(g.toast.as_ref().is_some_and(|t| t.0.contains("loaf of bread")));
    assert!(!g.give_bread(who), "a second loaf is not there");
}

#[test]
fn each_is_written_in_the_journal() {
    let mut g = noon();
    let keeper = inn_keeper(&g);
    g.begin_trade(keeper);
    let deal = g.deal_for(keeper, Item::Bread, false);
    assert!(g.make_offer(deal, talk::Tone::Plain));
    g.conv = None;
    let who = in_the_ring(&mut g);
    assert!(g.give_bread(who));
    let name = g.known.short_label(g.sim.world(), who);
    let text: Vec<String> = g.journal_entries(80).iter().map(|e| e.lines.iter().map(|l| l.0.clone()).collect::<Vec<_>>().join(" ")).collect();
    let coins = if deal.coins == 1 { "1 coin".to_string() } else { format!("{} coins", deal.coins) };
    assert!(text.iter().any(|t| *t == format!("You gave {name} a loaf.")), "{text:?}");
    assert!(text.iter().any(|t| *t == format!("Your first purchase: a loaf of bread for {coins}.")), "{text:?}");
}
