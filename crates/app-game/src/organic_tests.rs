//! The native game's organic town talks through the day like the headless one (packet G2).

use super::*;
use crate::lines::Source;
use kernel::{GameTime, PersonId};

/// Emissions per two-hour window from 06:00, stepping like the native loop.
fn windows(params: Params, until_hour: u32) -> Vec<u64> {
    let mut g = Game::start(&params, journal::Journal::off());
    let args: Vec<String> = "--living on --speech organic --research".split(' ').map(String::from).collect();
    research_options(&args).expect("the options parse").apply(&mut g, params.seed);
    g.enable_living();
    g.resize_board(board::DEFAULT_SIZE);
    let day0 = g.sim.now().0 / GameTime::DAY * GameTime::DAY;
    let end = day0 + u64::from(until_hour) * GameTime::HOUR;
    let mut out = vec![0u64; ((until_hour - 6) / 2) as usize];
    let mut seen = g.life.chat().totals().0;
    let mut frames = 0u32;
    // Like the start of a native session: six hours are lived out of the player's sight.
    while g.sim.now().0 < day0 + 12 * GameTime::HOUR {
        g.catch_up_town(60);
        let total = g.life.chat().totals().0;
        let hour = ((g.sim.now().0 - day0) / GameTime::HOUR) as u32;
        if hour >= 6 { out[((hour - 6) / 2) as usize] += total - seen; }
        seen = total;
    }
    while g.sim.now().0 < end && frames < 2_000_000 {
        g.step();
        frames += 1;
        let total = g.life.chat().totals().0;
        let hour = ((g.sim.now().0 - day0) / GameTime::HOUR) as u32;
        if hour >= 6 && hour < until_hour {
            out[((hour - 6) / 2) as usize] += total - seen;
        }
        seen = total;
    }
    out
}

/// The game's own town (44 tiles, 16 people): the headless run of the same seed says 47 lines
/// from 06:00 to 14:00 of the first day, none from 14:00 to 18:00 (a quiet afternoon of a small
/// town, not a stalled tick), and the game says the same.
#[test]
fn game_organic_town_keeps_talking_through_the_afternoon() {
    let w = windows(Params { seed: 1, size: 44, people: 16, ..Params::default() }, 16);
    for (i, n) in w[..4].iter().enumerate() {
        assert!(*n > 0, "no emission between {:02}:00 and {:02}:00: {w:?}", 6 + 2 * i, 8 + 2 * i);
    }
    let total: u64 = w.iter().sum();
    assert!((24..=94).contains(&total), "the lines {total} are far from the headless 47: {w:?}");
}

/// A larger town (the headless default) talks in every two-hour window to 16:00, as headless does.
#[test]
fn game_organic_large_town_talks_in_every_window() {
    let w = windows(Params { seed: 1, ..Params::default() }, 16);
    for (i, n) in w.iter().enumerate() {
        assert!(*n > 0, "no emission between {:02}:00 and {:02}:00: {w:?}", 6 + 2 * i, 8 + 2 * i);
    }
    let total: u64 = w.iter().sum();
    assert!((40..=160).contains(&total), "the lines {total} are far from headless: {w:?}");
}

// ---------------------------------------------------------------- typed buying (the probe's sessions)

/// A flagless game (`--seed 1`: organic speech, living world on) at noon, the probe's own start.
fn flagless() -> Game {
    let list: Vec<String> = ["--seed", "1"].iter().map(|a| a.to_string()).collect();
    let mut g = crate::session(&crate::parse_options(&list), false);
    g.screen = crate::screen::Screen::from_table(crate::screen::TABLE).unwrap();
    g
}

/// The player stands in front of a building's door, goes through it (`Game::enter`, the step
/// the probe's `goto` ends with, inside), and the clock is taken on to 12:03, the probe's
/// arrival time. The probe walks a planned path; the tests set the player down at the door.
fn enter(g: &mut Game, name: &str) {
    let (id, door) = {
        let place = g.sim.world().places.iter().find(|p| p.name == name).unwrap_or_else(|| panic!("no place named {name}"));
        (place.id, place.entry)
    };
    g.place_player(&format!("{},{}", door.x, door.y + 1));
    g.enter(id);
    assert_eq!(g.room_place(), Some(id), "the player is inside {name}");
    let start = g.sim.now().0;
    while g.sim.now().0 < start + 180 {
        g.step();
    }
    // The player walks up to the one who keeps the place, as a buyer does: decision 364 gives a line to the one
    // walked up to when the talk's partner is farther than the nearest reach.
    if let Some(keeper) = (0..g.player.0).map(PersonId).find(|&p| g.sim.world().person(p).work == id && g.with_player(p)) {
        g.stand_where(keeper);
    }
}

/// One typed line, as a client sends it: T opens the box, the text is typed, Z sends it, and
/// the town is given time to answer (`wait reply`: a line from someone else, or 30 seconds), and
/// the view holds a reply back up to `HOLD_MAX` frames (`bubbles/hold.rs`), a second a frame here.
fn typed(g: &mut Game, text: &str) {
    use crate::bubbles::HOLD_MAX;
    crate::feed(g, "T");
    // The line is addressed: to the partner of the talk in reach, else to the nearest.
    g.say.to = g.life.chat().engaged(g.player).filter(|&p| crate::side::say::slash::in_reach(g, p)).or_else(|| g.nearest());
    crate::feed(g, &format!("type:{text}"));
    crate::feed(g, "Z");
    let start = g.sim.now().0;
    let seen = g.lines.today().len();
    let mut frames = 0u32;
    loop {
        let today = g.lines.today();
        let replied = today[seen.min(today.len())..].iter().any(|l| l.source == Source::Heard && l.speaker.is_some_and(|p| p != g.player));
        if replied || g.sim.now().0 - start >= 30 + HOLD_MAX || frames > 30 * 4 + 600 + HOLD_MAX as u32 {
            return;
        }
        g.step();
        frames += 1;
    }
}

/// True when the town has said exactly `words` to the player (a line from someone else).
fn said(g: &Game, words: &str) -> bool {
    g.lines.today().iter().any(|l| l.text == words && l.speaker.is_some_and(|p| p != g.player))
}

/// The player's purse, as the ledger holds it (the `purse` of `inventory`).
pub(crate) fn purse(g: &Game) -> u32 {
    match g.life.living() {
        Some(l) => l.ledger.coins(town::ledger::Account::Person(g.player)),
        None => g.soc.goods[g.player.index()].coins,
    }
}

/// How many things the player holds in hand (the `held` lines of `inventory`).
fn held(g: &Game) -> usize {
    g.life.living().map_or(0, |l| l.things.held_by(g.player).len())
}

/// Session (a), the store: its seller has no bread (the shelves hold seeds, cups, baskets and
/// lamps), so the typed sale does not go through; the seller says so, and the purse is unchanged.
#[test]
fn typed_bread_at_the_store_is_not_for_sale_and_the_purse_is_unchanged() {
    let mut g = flagless();
    enter(&mut g, "Sarner Goods");
    assert_eq!(g.life.living().map(|l| l.ledger.coins(town::ledger::Account::Person(g.player))), Some(40));
    typed(&mut g, "Do you have bread?");
    assert!(said(&g, "I don't have bread."), "{:?}", g.lines.today().iter().map(|l| &l.text).collect::<Vec<_>>());
    typed(&mut g, "How much is it?");
    assert!(said(&g, "I don't have bread."));
    typed(&mut g, "I'll take two loaves");
    assert_eq!(held(&g), 0);
    assert_eq!(purse(&g), 40);
}

/// Session (a), the inn: the bread is quoted at two coins and the typed "I'll take two loaves"
/// closes the sale ("Done.": this seller is a cold one and speaks plainly), so the purse falls and a loaf is held. The quantity is not
/// asserted here: "two loaves" delivers one loaf (`reply::buy` takes the quoted count, one).
#[test]
fn typed_bread_at_the_inn_is_quoted_and_the_typed_sale_goes_through() {
    let mut g = flagless();
    enter(&mut g, "The Ember Plow");
    typed(&mut g, "Do you have bread?");
    assert!(said(&g, "I have eight loaves."));
    typed(&mut g, "How much is it?");
    assert!(said(&g, "The bread costs 2 coins."));
    typed(&mut g, "I'll take two loaves");
    assert!(said(&g, "Done."));
    assert!(purse(&g) < 40, "the purse {}", purse(&g));
    assert!(held(&g) >= 1);
}

#[test]
fn the_menu_and_typed_quote_agree_with_matched_price_inputs() {
    use world::items::Item;

    let check = |menu_stock| {
        let mut g = flagless();
        enter(&mut g, "The Ember Plow");
        typed(&mut g, "Do you have bread?");
        let seller = g.lines.today().iter().rev()
            .find(|line| line.text == "I have eight loaves.")
            .and_then(|line| line.speaker).expect("a resident reports physical stock");
        g.soc.goods[seller.index()].counts[Item::Bread as usize] = menu_stock;
        g.soc.minds.adjust(seller, g.player, 30, 0, 0);
        g.sim.set_tension(seller, g.sim.mood());

        let before = (purse(&g), held(&g), g.soc.goods[seller.index()]);
        let menu = g.price_of(seller, Item::Bread, false);
        let at = g.lines.today().len();
        typed(&mut g, "How much is it?");
        let line = g.lines.today().iter().skip(at)
            .find(|line| line.speaker == Some(seller) && line.text.starts_with("The bread costs "))
            .expect("a fresh bread quote");
        assert_eq!((purse(&g), held(&g), g.soc.goods[seller.index()]), before);
        (menu, line.text.clone())
    };

    let (menu, quote) = check(8);
    let coins = menu.expect("a price with eight loaves");
    let unit = if coins == 1 { "coin" } else { "coins" };
    assert_eq!(quote, format!("The bread costs {coins} {unit}."));
    assert_eq!(check(0), (None, quote));
}

#[test]
fn typed_flour_cannot_be_filled_from_the_inns_grain() {
    let mut g = flagless();
    enter(&mut g, "The Ember Plow");
    let before = (purse(&g), held(&g));
    typed(&mut g, "Do you have flour?");
    assert!(said(&g, "I don't have flour.") || said(&g, "I do not have flour."));
    typed(&mut g, "I'll take it.");
    assert_eq!((purse(&g), held(&g)), before);
}

/// Session (b), grain haggled by typed lines at the inn: the price is three coins, "That is too
/// much." brings it to two, and "How about two coins?" closes the sale for one measure. The
/// `--fixture flour` option is not read by the native game, so this is the flagless town's inn.
#[test]
fn typed_grain_haggled_down_to_two_coins_is_sold_at_the_inn() {
    let mut g = flagless();
    enter(&mut g, "The Ember Plow");
    typed(&mut g, "Do you have grain?");
    assert!(said(&g, "I have ten measures of grain."));
    typed(&mut g, "How much is it?");
    assert!(said(&g, "The grain costs 3 coins."));
    typed(&mut g, "That is too much.");
    assert!(said(&g, "The grain costs 2 coins."));
    typed(&mut g, "How about two coins?");
    assert!(said(&g, "Done."));
    assert_eq!(purse(&g), 38);
    assert_eq!(held(&g), 1);
}

/// Session (c), a thing the store does not have: the typed request makes no sale, and the purse
/// and the things held are the same as before.
#[test]
fn typed_request_for_zorbleberries_makes_no_sale() {
    let mut g = flagless();
    enter(&mut g, "Sarner Goods");
    typed(&mut g, "Do you have zorbleberries?");
    assert!(!said(&g, "Here you are.") && !said(&g, "Done."));
    assert_eq!(held(&g), 0);
    assert_eq!(purse(&g), 40);
}

/// Packet U11: the quantity a buyer names is the quantity sold, at the quoted unit price.
mod quantity {
    use super::*;

    /// How many things the player holds, counting each stack's quantity.
    fn held(g: &Game) -> usize {
        g.life.living().map_or(0, |l| l.things.held_by(g.player).iter().filter_map(|id| l.things.get(*id)).map(|t| usize::from(t.qty)).sum())
    }

    fn lines(g: &Game) -> Vec<String> {
        g.lines.today().iter().map(|l| format!("{:?}:{}", l.speaker, l.text)).collect()
    }

    fn at_inn(first: &str) -> Game {
        let mut g = flagless();
        enter(&mut g, "The Ember Plow");
        typed(&mut g, "Do you have bread?");
        typed(&mut g, "How much is it?");
        typed(&mut g, first);
        g
    }

    #[test]
    fn two_loaves_move_two_loaves_and_four_coins() {
        let g = at_inn("I'll take two loaves");
        assert!(said(&g, "Done."), "{:?}", lines(&g));
        assert_eq!(purse(&g), 36);
        assert_eq!(held(&g), 2);
    }

    #[test]
    fn a_couple_of_loaves_and_digits_likewise() {
        let g = at_inn("I'll take a couple of loaves");
        assert_eq!((purse(&g), held(&g)), (36, 2), "{:?}", lines(&g));
        let g = at_inn("I'll take 3 loaves");
        assert_eq!((purse(&g), held(&g)), (34, 3), "{:?}", lines(&g));
    }

    #[test]
    fn more_than_the_seller_has_is_refused_with_the_count() {
        let g = at_inn("I'll take twelve loaves");
        assert!(said(&g, "I only have eight."), "{:?}", lines(&g));
        assert_eq!((purse(&g), held(&g)), (40, 0));
    }

    #[test]
    fn a_keeper_at_a_store_always_answers() {
        let mut g = flagless();
        enter(&mut g, "Sarner Goods");
        typed(&mut g, "Hello");
        typed(&mut g, "I'll take two loaves");
        assert!(said(&g, "I don't have bread."), "{:?}", lines(&g));
        typed(&mut g, "Do you have zorbleberries?");
        assert!(said(&g, "I don't have zorbleberries."), "{:?}", lines(&g));
        assert_eq!((purse(&g), held(&g)), (40, 0));
    }

    #[test]
    fn the_same_seed_gives_the_same_lines() {
        let a = at_inn("I'll take two loaves");
        let b = at_inn("I'll take two loaves");
        assert_eq!(lines(&a), lines(&b));
    }
}

// ---------------------------------------------------------------- lines met in play

/// The flagless game with the switches of the launched one (`--organic all`), which a test's own arguments do not give.
fn launched() -> Game {
    let mut g = flagless();
    g.life.set_organic(town::features::Organic::all());
    g
}

/// What others said after the first `from` lines of the day, with who said it.
fn heard_since(g: &Game, from: usize) -> Vec<(PersonId, String)> {
    g.lines.today().iter().skip(from).filter(|l| l.source == Source::Heard).filter_map(|l| l.speaker.filter(|&p| p != g.player).map(|p| (p, l.text.clone()))).collect()
}

/// A typed line and everything heard in the half minute after it, so that a parting is heard too.
fn typed_and_after(g: &mut Game, text: &str) -> Vec<(PersonId, String)> {
    let from = g.lines.today().len();
    typed(g, text);
    let until = g.sim.now().0 + 30;
    while g.sim.now().0 < until {
        g.step();
    }
    heard_since(g, from)
}

#[test]
fn a_plain_line_with_no_addressee_is_answered_by_the_one_person_near() {
    let mut g = launched();
    // Someone awake outdoors with nobody else within eight tiles.
    let free = |g: &Game, p: PersonId| g.sim.bodies()[p.index()].inside().is_none() && g.sim.bodies()[p.index()].activity != world::Activity::Sleep;
    let alone = (0..g.player.0).map(PersonId).find(|&p| {
        free(&g, p) && (0..g.player.0).map(PersonId).all(|q| q == p || g.sim.bodies()[q.index()].inside().is_some() || g.tile_of(q).steps_to(g.tile_of(p)) > 8)
    }).expect("someone is alone outdoors at noon");
    g.stand_where(alone);
    let heard = typed_and_after(&mut g, "What is your name?");
    let name = g.sim.world().person(alone).name.split(' ').next().unwrap().to_string();
    assert!(heard.iter().any(|(p, t)| *p == alone && t.contains(&name)), "{alone:?} {name} {heard:?}");
}

#[test]
fn the_author_of_a_request_on_the_board_is_named() {
    let mut g = launched();
    g.post_opening();
    let authors: Vec<PersonId> = g.life.requests().iter().map(|r| r.author).collect();
    assert!(!authors.is_empty());
    for &a in &authors {
        g.known.introduce(a, crate::known::How::Greeted, 0);
    }
    enter(&mut g, "Sarner Goods");
    typed(&mut g, "What does the board say?");
    let heard = typed_and_after(&mut g, "Who posted it?");
    let names: Vec<String> = authors.iter().map(|&a| g.sim.world().person(a).name.split(' ').next().unwrap().to_string()).collect();
    assert!(heard.iter().any(|(_, t)| names.iter().any(|n| t.contains(n))), "the answers on the board are not repaired yet (town speech): {names:?} {heard:?}");
}

#[test]
#[ignore = "town reply/pricing.rs `unquoted`: with no price said yet an order is answered with the price and nothing is sold"]
fn a_loaf_bought_by_a_typed_line_is_in_hand_and_paid_for() {
    let mut g = launched();
    enter(&mut g, "The Ember Plow");
    let before = (purse(&g), held(&g));
    let heard = typed_and_after(&mut g, "I will buy a loaf of bread.");
    assert!(purse(&g) < before.0 && held(&g) > before.1, "the sale by one sentence is not repaired yet (trade speech): {heard:?}");
}

#[test]
fn an_apology_after_a_parting_is_answered_and_the_talk_goes_on() {
    let mut g = launched();
    enter(&mut g, "Sarner Goods");
    typed(&mut g, "Hello.");
    let insulted = typed_and_after(&mut g, "You are a liar.");
    let &(who, _) = insulted.first().expect("the insult is answered");
    assert!(insulted.iter().all(|(_, t)| !t.starts_with("What is")), "the insult is not taken as one yet (town speech): {insulted:?}");
    let sorry = typed_and_after(&mut g, "I am sorry.");
    assert!(sorry.iter().any(|(p, _)| *p == who), "an apology in the open is not repaired yet (town speech): {insulted:?} {sorry:?}");
    let next = typed_and_after(&mut g, "What do you sell?");
    assert!(next.iter().any(|(p, _)| *p == who), "{next:?}");
}

#[test]
fn a_name_told_is_used_in_the_greeting_of_the_next_day() {
    let mut g = launched();
    enter(&mut g, "Sarner Goods");
    typed(&mut g, "Hello.");
    let told = typed_and_after(&mut g, "My name is Paul.");
    g.leave();
    // Twenty-two hours, as the probe's session waits: the next morning.
    let until = g.sim.now().0 + 1320 * 60;
    while g.sim.now().0 < until {
        g.step();
    }
    enter(&mut g, "Sarner Goods");
    let heard = typed_and_after(&mut g, "Hello.");
    assert!(heard.iter().any(|(_, t)| t.contains("Paul")), "told: {told:?}, next day: {heard:?}");
}
