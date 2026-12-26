use super::*;
use crate::screen::Screen;
use kernel::PersonId;
use platform::{Button, Mouse};
use talk::Tone;
use world::items::Item;
use world::Params;

/// The player without the jerkin a game begins in (decision 506): these tests are about what the player picks up, puts
/// on and takes off, and give the armour themselves.
fn bare(mut g: Game) -> Game {
    let mine = &mut g.soc.goods[g.player.index()];
    mine.worn = None;
    while mine.take(Item::Jerkin, 1) {}
    g
}

/// A new game with the side shown, cut by the default table.
fn split() -> Game {
    let mut g = bare(Game::new(&Params::default()));
    g.screen = Screen::from_table(crate::screen::TABLE).unwrap();
    g
}

fn tap(g: &mut Game, k: Key) {
    g.key(k, true);
    g.key(k, false);
}

fn hold(g: &mut Game, k: Key, frames: u32) {
    g.key(k, true);
    for _ in 0..frames {
        g.step();
    }
    g.key(k, false);
}

#[test]
fn w_a_s_d_walk_the_same_at_two_frame_sizes_and_keep_the_world_its_keys() {
    for letter in [Key::WalkRight, Key::WalkLeft, Key::WalkUp, Key::WalkDown] {
        let (mut a, mut b) = (split(), split());
        b.screen = Screen::from_table_at(crate::screen::TABLE, 640, 480).unwrap();
        hold(&mut a, letter, 20);
        hold(&mut b, letter, 20);
        assert_eq!((a.x, a.y), (b.x, b.y), "{letter:?}");
        assert_eq!(a.hash(), b.hash(), "{letter:?}");
        assert_eq!(a.focus.holder(), Holder::World);
    }
    let mut g = split();
    let start = (g.x, g.y);
    hold(&mut g, Key::WalkRight, 20);
    assert_ne!((g.x, g.y), start, "the player did not move");
}

#[test]
fn an_arrow_under_the_split_moves_the_books_cursor_and_the_player_stays() {
    let mut g = split();
    let start = (g.x, g.y);
    hold(&mut g, Key::Down, 20);
    assert_eq!(g.focus.holder(), Holder::Book);
    assert_eq!(g.focus.row, 0, "the first arrow only gives the book the keys");
    hold(&mut g, Key::Down, 20);
    assert_eq!(g.focus.row, 1);
    hold(&mut g, Key::Up, 20);
    assert_eq!(g.focus.row, 0);
    assert_eq!((g.x, g.y), start);
    // W, A, S, D still walk while the book has the keys.
    hold(&mut g, Key::WalkRight, 20);
    assert_ne!((g.x, g.y), start);
    assert_eq!(g.focus.holder(), Holder::Book);
    // Left and Right turn the page.
    let t = tab(&g);
    tap(&mut g, Key::Right);
    assert_eq!(tab(&g), (t + 1) % TABS);
    tap(&mut g, Key::Left);
    assert_eq!(tab(&g), t);
}

#[test]
fn tab_cycles_the_holders_and_esc_steps_back() {
    let mut g = split();
    for want in [Holder::Book, Holder::Chat, Holder::World, Holder::Book] {
        tap(&mut g, Key::Menu);
        assert_eq!(g.focus.holder(), want);
    }
    tap(&mut g, Key::Menu);
    assert_eq!(g.focus.holder(), Holder::Chat);
    tap(&mut g, Key::Cancel);
    assert_eq!(g.focus.holder(), Holder::Book);
    tap(&mut g, Key::Cancel);
    assert_eq!(g.focus.holder(), Holder::World);
    tap(&mut g, Key::Cancel);
    assert_eq!(g.focus.holder(), Holder::World);
}

#[test]
fn the_letters_open_their_pages_in_the_side() {
    let mut g = split();
    for (page, name) in [(0u8, "Self"), (1, "Things"), (2, "People"), (3, "Requests"), (4, "Journal"), (5, "Gear")] {
        tap(&mut g, Key::WalkDown);
        tap(&mut g, Key::Page(page));
        assert_eq!(g.focus.holder(), Holder::Book);
        assert_eq!(tab(&g), page as usize);
        assert_eq!(model(&g).tab, page as usize);
        assert_eq!(crate::book::SECTIONS[g.book.section], name);
        tap(&mut g, Key::Cancel);
        assert_eq!(g.focus.holder(), Holder::World);
    }
}

#[test]
fn enter_on_a_thing_uses_it() {
    // The first thing used directly, as the old book's Z did.
    let mut old = split();
    let first = old.inventory()[0].0;
    old.use_item(first);
    let mut new = split();
    for k in [Key::Page(1), Key::Confirm, Key::Cancel] {
        tap(&mut new, k);
    }
    let before = split().inventory();
    assert_ne!(old.inventory(), before, "nothing was used");
    assert_eq!(new.inventory(), old.inventory());
    assert_eq!(new.hash(), old.hash());
    // Two clicks on the row do the same.
    let mut clicked = split();
    tap(&mut clicked, Key::Page(1));
    tap(&mut clicked, Key::Cancel);
    let (x, y) = row_pixel(&clicked, first).expect("a row to click");
    press(&mut clicked, x, y);
    lift(&mut clicked, x, y);
    clicked.step();
    press(&mut clicked, x, y);
    lift(&mut clicked, x, y);
    assert_eq!(clicked.focus.holder(), Holder::Book);
    assert_eq!(clicked.inventory(), old.inventory());
    assert_eq!(clicked.soc.goods[clicked.player.index()], old.soc.goods[old.player.index()]);
}

#[test]
fn book_enter_says_what_was_used() {
    // Fault I2: Enter on the first thing used it and said nothing. The toast names it now.
    let mut g = split();
    let (item, n) = g.inventory()[0];
    tap(&mut g, Key::Page(1));
    tap(&mut g, Key::Confirm);
    let said = g.toast.as_ref().map(|t| t.0.clone()).expect("a toast");
    assert!(said.contains(item.name()), "{said}");
    assert_eq!(g.inventory().iter().find(|(i, _)| *i == item).map_or(0, |&(_, k)| k), n - 1);
}

/// The row of the gear page that holds `item`, as the page draws it.
fn gear_row(g: &Game, item: Item) -> usize {
    model(g).gear.iter().position(|r| r.name.ends_with(item.name())).expect("a gear row for the item")
}

/// The demo town at noon, and its stall keeper (as the shop's tests have it).
fn noon() -> (Game, PersonId) {
    let mut g = bare(Game::new(&Params { seed: 1, size: 44, people: 16, ..Params::default() }));
    g.sim.advance(6 * 3600);
    let keeper = (0..16).map(PersonId).find(|&p| g.soc.trades[p.index()] == genesis::STALL_KEEPER).expect("a stall keeper");
    (g, keeper)
}

#[test]
fn the_gear_page_lists_every_item_after_a_purchase() {
    let (mut g, keeper) = noon();
    g.screen = Screen::from_table(crate::screen::TABLE).unwrap();
    g.begin_trade(keeper);
    let (item, _) = g.soc.goods[keeper.index()].items()[0];
    let deal = g.deal_for(keeper, item, false);
    assert!(g.make_offer(deal, Tone::Plain));
    assert!(g.inventory().iter().any(|&(i, _)| i == item), "the purchase did not arrive");
    // The trade window keeps the keys until it is closed; the player leaves it first.
    g.conv = None;
    tap(&mut g, Key::Page(5));
    let m = model(&g);
    assert_eq!(m.tab, 5);
    assert_eq!(m.gear.len(), 2 + g.inventory().len());
    for (held, n) in g.inventory() {
        let row = m.gear.iter().find(|r| r.name == held.count_words(n)).unwrap_or_else(|| panic!("no row for {}", held.name()));
        assert!(row.text.to_lowercase().starts_with(held.category()) && row.text.contains(held.use_word()), "{}", row.text);
    }
    for line in m.gear.iter().take(2) {
        assert!(line.name.is_empty() && line.text.ends_with('.'), "{line:?}");
    }
}

#[test]
fn enter_on_the_gear_page_wears_and_takes_off_armour() {
    let mut g = split();
    let me = g.player.index();
    g.soc.goods[me].add(Item::Jerkin, 1);
    tap(&mut g, Key::Page(5));
    assert_eq!(g.focus.holder(), Holder::Book);
    let row = gear_row(&g, Item::Jerkin);
    g.focus.row = row;
    tap(&mut g, Key::Confirm);
    assert_eq!(g.soc.goods[me].worn, Some(Item::Jerkin));
    let m = model(&g);
    assert_eq!(m.gear[1].text, "Worn on the body: leather jerkin.");
    assert_eq!(m.gear[row].text, "Armour: wear on the body. Worn now.");
    assert_eq!(g.focus.row, row, "the cursor stays on the row");
    tap(&mut g, Key::Confirm);
    assert_eq!(g.soc.goods[me].worn, None);
    assert_eq!(model(&g).gear[1].text, "Worn on the body: nothing.");
    assert_eq!(g.soc.goods[me].count(Item::Jerkin), 1, "taking off does not give the item away");
}

/// The cursor of the gear page is on an item row: the first item on opening, Down moves
/// to the next item, Up from the first item stays, and with no items there is no cursor.
#[test]
fn the_gear_cursor_moves_over_items_only() {
    let mut g = split();
    tap(&mut g, Key::Page(5));
    let rows = g.gear_rows();
    let loaf = rows.iter().position(|r| r.item == Some(Item::Bread)).expect("a loaf");
    let hides = rows.iter().position(|r| r.item == Some(Item::Hide)).expect("hides");
    assert_eq!(cursor(&g), Some(loaf), "opening selects the first item, not a slot line");
    tap(&mut g, Key::Down);
    assert_eq!(cursor(&g), Some(hides));
    tap(&mut g, Key::Up);
    assert_eq!(cursor(&g), Some(loaf));
    tap(&mut g, Key::Up);
    assert_eq!(cursor(&g), Some(loaf), "Up from the first item stays");
    let me = g.player.index();
    g.soc.goods[me] = world::items::Holdings::default();
    tap(&mut g, Key::Page(5));
    assert_eq!(cursor(&g), None, "no items, no bar");
}

/// A press of the left button at a pixel, as the window reports it, then one frame.
fn press(g: &mut Game, x: i32, y: i32) {
    let left = Button { down: true, pressed: true, released: false };
    crate::side::mouse(g, Mouse { x, y, over: true, left, ..Mouse::default() });
    g.step();
}

/// The button coming up at a pixel; no frame passes, so what it did can be read in the same one.
fn lift(g: &mut Game, x: i32, y: i32) {
    let left = Button { down: false, pressed: false, released: true };
    crate::side::mouse(g, Mouse { x, y, over: true, left, ..Mouse::default() });
}

/// The pixel of a row of an item on the page now open.
fn at_item(g: &Game, item: Item) -> (i32, i32) {
    row_pixel(g, item).expect("the item has a row")
}

/// The middle of the card's face, and of the world.
fn figure(g: &Game) -> (i32, i32) {
    let r = card_rect(g).unwrap();
    (r.x + 14, r.y + r.h / 2)
}

fn world_middle(g: &Game) -> (i32, i32) {
    (g.screen.world.x + g.screen.world.w / 2, g.screen.world.y + g.screen.world.h / 2)
}

/// The picture of the character on the card, as drawn now.
fn preview(g: &Game) -> Option<pane::model::Portrait> {
    crate::side::focus::model(g).portrait
}

/// The gear page of a game whose player carries a jerkin and a knife.
fn armed() -> Game {
    let mut g = split();
    let me = g.player.index();
    g.soc.goods[me].add(Item::Jerkin, 1);
    g.soc.goods[me].add(Item::Knife, 1);
    tap(&mut g, Key::Page(5));
    g
}

#[test]
fn click_selects() {
    let mut g = armed();
    let me = g.player.index();
    let before = g.soc.goods[me];
    let (x, y) = at_item(&g, Item::Jerkin);
    press(&mut g, x, y);
    lift(&mut g, x, y);
    assert_eq!(g.focus.row, gear_row(&g, Item::Jerkin));
    assert_eq!(g.focus.holder(), Holder::Book);
    assert_eq!(g.soc.goods[me], before, "one click chooses and uses nothing");
    // A click on another item moves the choice; two clicks far apart in time are two clicks.
    let (kx, ky) = at_item(&g, Item::Knife);
    for _ in 0..60 {
        g.step();
    }
    press(&mut g, kx, ky);
    lift(&mut g, kx, ky);
    assert_eq!(g.focus.row, gear_row(&g, Item::Knife));
    let (x, y) = at_item(&g, Item::Jerkin);
    press(&mut g, x, y);
    lift(&mut g, x, y);
    for _ in 0..60 {
        g.step();
    }
    press(&mut g, x, y);
    lift(&mut g, x, y);
    assert_eq!(g.soc.goods[me], before, "slow clicks never use");
}

#[test]
fn double_click_uses() {
    let mut g = armed();
    let me = g.player.index();
    let (x, y) = at_item(&g, Item::Jerkin);
    press(&mut g, x, y);
    lift(&mut g, x, y);
    press(&mut g, x, y);
    lift(&mut g, x, y);
    assert_eq!(g.soc.goods[me].worn, Some(Item::Jerkin));
    assert_eq!(model(&g).gear[1].text, "Worn on the body: leather jerkin.");
    // On the things page, two clicks on food eat it, as Enter does.
    let mut h = split();
    tap(&mut h, Key::Page(1));
    let (item, n) = h.inventory()[0];
    let (x, y) = at_item(&h, item);
    press(&mut h, x, y);
    lift(&mut h, x, y);
    press(&mut h, x, y);
    lift(&mut h, x, y);
    assert_eq!(h.inventory().iter().find(|(i, _)| *i == item).map_or(0, |&(_, k)| k), n - 1);
    assert!(h.toast.as_ref().is_some_and(|t| t.0.contains(item.name())), "{:?}", h.toast);
}

#[test]
fn drag_to_figure_equips() {
    let mut g = armed();
    let me = g.player.index();
    let bare = preview(&g);
    assert!(bare.is_some(), "the card shows the character");
    let (x, y) = at_item(&g, Item::Jerkin);
    press(&mut g, x, y);
    let (u, v) = figure(&g);
    lift(&mut g, u, v);
    assert_eq!(g.soc.goods[me].worn, Some(Item::Jerkin));
    // The preview is the same frame's: no step passed since the button came up.
    let dressed = preview(&g);
    assert_ne!(dressed, bare, "the jerkin shows on the figure");
    let (x, y) = at_item(&g, Item::Knife);
    press(&mut g, x, y);
    lift(&mut g, u, v);
    assert_eq!(g.soc.goods[me].wielded, Some(Item::Knife));
    assert_ne!(preview(&g), dressed, "the knife shows in the hand");
    assert!(g.focus.row == gear_row(&g, Item::Knife), "the cursor follows the item");
}

#[test]
fn the_card_shows_the_character_while_an_item_is_carried_over_a_stranger() {
    let (mut g, _) = noon();
    g.screen = Screen::from_table(crate::screen::TABLE).unwrap();
    let me = g.player.index();
    g.soc.goods[me].add(Item::Jerkin, 1);
    let who = (0..g.player.0).map(PersonId).find(|p| g.sim.bodies()[p.index()].inside().is_none()).expect("somebody outdoors");
    let at = g.tile_of(who);
    'near: for dy in -1..=1 {
        for dx in -1..=1 {
            let p = world::Pos::new(at.x + dx, at.y + dy);
            if (dx, dy) != (0, 0) && g.standable(p) {
                g.place_player(&format!("{},{}", p.x, p.y));
                g.step();
                if crate::side::focus::target(&g).is_some() {
                    break 'near;
                }
            }
        }
    }
    assert!(crate::side::focus::target(&g).is_some(), "someone is in the ring");
    tap(&mut g, Key::Page(5));
    assert_ne!(crate::side::focus::model(&g).title, "You");
    let (x, y) = at_item(&g, Item::Jerkin);
    press(&mut g, x, y);
    let (u, v) = figure(&g);
    crate::side::mouse(&mut g, Mouse { x: u, y: v, over: true, ..Mouse::default() });
    assert_eq!(crate::side::focus::model(&g).title, "You", "carried over the card, the card is the character's");
    lift(&mut g, u, v);
    assert_eq!(g.soc.goods[me].worn, Some(Item::Jerkin));
}

#[test]
fn wielding_says_in_hand() {
    let mut g = armed();
    let row = gear_row(&g, Item::Knife);
    g.focus.row = row;
    tap(&mut g, Key::Confirm);
    assert_eq!(g.toast.as_ref().map(|t| t.0.as_str()), Some("You take the knife in hand."));
    tap(&mut g, Key::Confirm);
    assert_eq!(g.toast.as_ref().map(|t| t.0.as_str()), Some("You put the knife away."));
}

#[test]
fn wearing_says_put_on() {
    let mut g = armed();
    g.focus.row = gear_row(&g, Item::Jerkin);
    tap(&mut g, Key::Confirm);
    assert_eq!(g.toast.as_ref().map(|t| t.0.as_str()), Some("You put on the leather jerkin."));
    tap(&mut g, Key::Confirm);
    assert_eq!(g.toast.as_ref().map(|t| t.0.as_str()), Some("You take off the leather jerkin."));
    let mut h = split();
    tap(&mut h, Key::Page(1));
    tap(&mut h, Key::Confirm);
    assert!(h.toast.as_ref().is_some_and(|t| t.0.starts_with("You eat ")), "{:?}", h.toast);
}

/// Drops the item of the open page's first row by the mouse, and gives the world the keys.
fn drop_first(g: &mut Game) -> Item {
    let (item, _) = g.inventory()[0];
    let (x, y) = at_item(g, item);
    press(g, x, y);
    let (u, v) = world_middle(g);
    lift(g, u, v);
    tap(g, Key::Cancel);
    item
}

#[test]
fn a_dropped_pile_is_picked_up() {
    // By E, standing on it.
    let mut g = split();
    tap(&mut g, Key::Page(1));
    let item = drop_first(&mut g);
    assert_eq!(g.focus.holder(), Holder::World);
    assert_eq!(g.ground.len(), 1);
    tap(&mut g, Key::Act);
    assert!(g.ground.is_empty(), "the pile is gone");
    assert_eq!(g.toast.as_ref().map(|t| t.0.clone()), Some(format!("You pick up {}.", item.count_words(1))));
    // By a click on its tile.
    let mut h = split();
    tap(&mut h, Key::Page(1));
    drop_first(&mut h);
    assert_eq!(h.ground[0].floor, h.floor);
    // Seen from a tile away, so that the player does not stand over it.
    let pile = crate::game::spot_on(h.floor, h.ground[0].x, h.ground[0].y);
    h.teleport(h.floor, h.x, h.y - world::built::UNIT);
    crate::view::settle(&mut h);
    let (px, py) = (0..60).find_map(|up| crate::view::project::spot_px(&h, pile, up).filter(|&(x, y)| crate::view::project::pick_pile(&h, x, y) == Some(0))).expect("the pile is seen");
    press(&mut h, px, py);
    lift(&mut h, px, py);
    assert!(h.ground.is_empty(), "a click on the pile takes it");
}

#[test]
fn a_drop_then_pick_up_leaves_the_counts_unchanged() {
    let mut g = split();
    let me = g.player.index();
    let before = g.soc.goods[me];
    tap(&mut g, Key::Page(1));
    drop_first(&mut g);
    assert_ne!(g.soc.goods[me], before);
    tap(&mut g, Key::Act);
    assert_eq!(g.soc.goods[me], before);
    assert!(g.ground.is_empty());
}

#[test]
fn drag_to_world_drops() {
    let mut g = split();
    tap(&mut g, Key::Page(1));
    let (item, n) = g.inventory()[0];
    let lies = crate::game::Dropped { floor: g.floor, x: g.x, y: g.y, item };
    let (x, y) = at_item(&g, item);
    press(&mut g, x, y);
    let (u, v) = world_middle(&g);
    lift(&mut g, u, v);
    assert_eq!(g.inventory().iter().find(|(i, _)| *i == item).map_or(0, |&(_, k)| k), n - 1);
    assert_eq!(g.ground, vec![lies], "it lies where the player stands");
    assert!(g.toast.as_ref().is_some_and(|t| t.0.starts_with("You drop")), "{:?}", g.toast);
    // A drop moves the hash only once something lies on the ground.
    assert_ne!(g.hash(), split().hash());
    // A worn thing dropped, the last of it, is no longer worn.
    let mut h = armed();
    let me = h.player.index();
    let (x, y) = at_item(&h, Item::Jerkin);
    press(&mut h, x, y);
    let (u, v) = figure(&h);
    lift(&mut h, u, v);
    assert_eq!(h.soc.goods[me].worn, Some(Item::Jerkin));
    let (x, y) = at_item(&h, Item::Jerkin);
    press(&mut h, x, y);
    let (u, v) = world_middle(&h);
    lift(&mut h, u, v);
    assert_eq!(h.soc.goods[me].worn, None);
    assert_eq!(h.soc.goods[me].count(Item::Jerkin), 0);
}

#[test]
fn a_refused_drag_says_why() {
    let mut g = armed();
    let me = g.player.index();
    let before = g.soc.goods[me];
    // Hides are goods: the check refuses them as use, in the words the key gives.
    let (x, y) = at_item(&g, Item::Hide);
    press(&mut g, x, y);
    let (u, v) = figure(&g);
    lift(&mut g, u, v);
    let said = g.toast.as_ref().map(|t| t.0.clone()).expect("a toast");
    let mut by_key = split();
    by_key.soc.goods[me].add(Item::Jerkin, 1);
    tap(&mut by_key, Key::Page(1));
    let hides = by_key.inventory().iter().position(|(i, _)| *i == Item::Hide).unwrap();
    by_key.focus.row = hides;
    tap(&mut by_key, Key::Confirm);
    assert_eq!(Some(said.clone()), by_key.toast.as_ref().map(|t| t.0.clone()));
    assert_eq!(said, "That is for trade, not for use.");
    assert_eq!(g.soc.goods[me], before, "a refused drag changes nothing");
    // What is on already says so, and stays on.
    let (x, y) = at_item(&g, Item::Jerkin);
    press(&mut g, x, y);
    lift(&mut g, u, v);
    let (x, y) = at_item(&g, Item::Jerkin);
    press(&mut g, x, y);
    lift(&mut g, u, v);
    assert_eq!(g.soc.goods[me].worn, Some(Item::Jerkin));
    assert_eq!(g.toast.as_ref().map(|t| t.0.as_str()), Some("That is on already."));
    // A drag that ends on the status (neither the figure nor the world) changes nothing.
    let held = g.soc.goods[me];
    let (x, y) = at_item(&g, Item::Bread);
    press(&mut g, x, y);
    let side = g.screen.side;
    lift(&mut g, side.x + 2, side.y + 2);
    assert_eq!(g.soc.goods[me], held);
    assert!(g.ground.is_empty());
}

/// The things and the card of the old test are the same as before the mouse got them.
#[test]
fn a_click_on_the_gear_page_chooses_a_row_and_uses_nothing() {
    let mut g = split();
    let me = g.player.index();
    g.soc.goods[me].add(Item::Jerkin, 1);
    tap(&mut g, Key::Page(5));
    let before = g.hash();
    let row = gear_row(&g, Item::Jerkin);
    click(&mut g, BookHit { choice: Choice::None, row: Some(row) }, 0, 0);
    assert_eq!(g.focus.row, row);
    assert_eq!(g.soc.goods[me].worn, None);
    assert_eq!(g.hash(), before);
}

/// The book's rectangle on the split screen.
fn book_rect(g: &Game) -> Rect {
    let placed = crate::screen::solve(g.screen.table, g.screen.frame).unwrap();
    pane::layout::find(&placed, "book").unwrap().rect
}

#[test]
fn a_click_on_a_tab_opens_it_and_a_click_on_the_world_is_not_the_sides() {
    let mut g = split();
    let r = book_rect(&g);
    let journal = (r.x..r.x + r.w).flat_map(|x| (r.y..r.y + 24).map(move |y| (x, y))).find(|&(x, y)| hit(&g, g.screen.frame, r, x, y).choice == Choice::Tab(4)).expect("the journal tab");
    assert!(crate::side::click(&mut g, journal.0, journal.1));
    assert_eq!((tab(&g), g.focus.holder()), (4, Holder::Book));
    let w = g.screen.world;
    assert!(!crate::side::click(&mut g, w.x + w.w / 2, w.y + w.h / 2));
}

#[test]
fn the_book_draws_only_inside_its_rectangle() {
    const SENTINEL: u8 = 250;
    let mut g = split();
    tap(&mut g, Key::Page(2));
    tap(&mut g, Key::Down);
    let r = book_rect(&g);
    let theme = Theme::generate(1, &present::palette::PALETTES[0].colors);
    let font = Font::proportional();
    for t in 0..TABS {
        open_tab(&mut g, t);
        let mut frame = crate::screen::test_frame();
        frame.pixels.fill(SENTINEL);
        let input = Input::default();
        let m = model(&g);
        {
            let mut surface = FrameSurface::new(&mut frame);
            let mut painter = Painter::new(&mut surface);
            let mut ui = Ui::docked(&mut painter, &theme, &font, &input, r, true);
            pane::widgets::book_at(&mut ui, r, &m, true, &[], cursor(&g));
        }
        let w = frame.w as i32;
        for (i, p) in frame.pixels.iter().enumerate() {
            let (x, y) = (i as i32 % w, i as i32 / w);
            assert!(r.contains(x, y) || *p == SENTINEL, "tab {t} drew at {x},{y} outside {r:?}");
        }
    }
}

#[test]
fn the_demo_scripts_give_the_same_digest_with_either_table() {
    let scripts = [
        "choose:Wait,choose:Dawn,choose:Finish",
        "choose:Bread,choose:Wait,choose:Dawn,choose:Finish",
        "choose:Ask,choose:Share,choose:Sponsor,choose:Wait,choose:Dawn,choose:Finish",
        "X,Tab,choose:Bread,choose:Wait,choose:Dawn,choose:Finish",
        "Right:40,Down:20,Wait:300,Left:30,choose:Wait,choose:Dawn,choose:Finish",
    ];
    for script in scripts {
        let args: Vec<String> = ["--seed", "2", "--demo", "evening", "--scenario", script].iter().map(|a| a.to_string()).collect();
        let o = crate::parse_options(&args);
        let digest = |s: Screen| crate::try_play_in(&o, s).expect("scripted play").winter_summary();
        let left = digest(Screen::from_table_at("root = row side:40 world:60", 640, 480).unwrap());
        assert_eq!(digest(Screen::from_table_at(crate::screen::TABLE, 960, 540).unwrap()), left, "{script}");
    }
}
