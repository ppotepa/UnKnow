use super::*;
use crate::screen::Screen;
use platform::{Button, Mouse};
use world::Params;

const SIZES: [(i32, i32); 2] = [(960, 540), (640, 480)];

fn at(w: i32, h: i32) -> Game {
    let mut g = Game::new(&Params::default(), 32);
    g.screen = Screen::from_table_at(crate::screen::TABLE, w, h).unwrap();
    g
}

fn tap(g: &mut Game, k: Key) {
    g.key(k, true);
    g.key(k, false);
}

fn click_at(g: &mut Game, x: i32, y: i32) {
    let left = Button { down: true, pressed: true, released: false };
    crate::side::mouse(g, Mouse { x, y, over: true, left, ..Mouse::default() });
    g.step();
    let left = Button { down: false, pressed: false, released: true };
    crate::side::mouse(g, Mouse { x, y, over: true, left, ..Mouse::default() });
}

fn book_rect(g: &Game) -> Rect {
    let placed = crate::screen::solve(g.screen.table, g.screen.frame).unwrap();
    pane::layout::find(&placed, "book").unwrap().rect
}

/// A pixel on the tab of page `t`, found by asking the drawn book what a press there chooses.
fn tab_pixel(g: &Game, t: usize) -> (i32, i32) {
    let r = book_rect(g);
    for y in r.y..r.y + 26 {
        for x in r.x..r.x + r.w {
            if hit(g, g.screen.frame, r, x, y).choice == Choice::Tab(t) {
                return (x, y);
            }
        }
    }
    panic!("no tab {t} in the book");
}

/// A pixel on a row of the open page, found the same way.
fn row_at(g: &Game, row: usize) -> Option<(i32, i32)> {
    let r = book_rect(g);
    let x = r.x + r.w / 2;
    (r.y..r.y + r.h).find(|&y| hit(g, g.screen.frame, r, x, y).row == Some(row)).map(|y| (x, y))
}

#[test]
fn every_page_opens_by_its_key_and_by_a_click_on_its_tab() {
    let names = ["Self", "Things", "People", "Requests", "Journal", "Gear", "Map"];
    for (w, h) in SIZES {
        for (t, name) in names.iter().enumerate() {
            let mut g = at(w, h);
            tap(&mut g, Key::Page(t as u8));
            assert_eq!((g.focus.holder(), tab(&g), model(&g).tab), (Holder::Book, t, t), "key {t} at {w}");
            assert_eq!(crate::book::SECTIONS[g.book.section], *name);
            // From another page, a click on the tab.
            let mut g = at(w, h);
            open_tab(&mut g, (t + 1) % TABS);
            let (x, y) = tab_pixel(&g, t);
            click_at(&mut g, x, y);
            assert_eq!((g.focus.holder(), tab(&g)), (Holder::Book, t), "click {t} at {w}");
        }
    }
}

#[test]
fn a_click_on_a_row_of_a_read_page_chooses_it() {
    for (w, h) in SIZES {
        // The Self page is the character's portrait and has no rows; the Things page lists what is carried.
        let mut g = at(w, h);
        for item in [Item::Bread, Item::Wood, Item::Hide, Item::Herbs] {
            g.soc.goods[g.player.index()].add(item, 1);
        }
        tap(&mut g, Key::Page(1));
        assert!(model(&g).things.len() > 3, "{:?}", model(&g).things);
        let (x, y) = row_at(&g, 2).expect("row 2 is drawn");
        click_at(&mut g, x, y);
        assert_eq!(cursor(&g), Some(2), "at {w}");
    }
}

#[test]
fn the_wheel_moves_down_a_list_longer_than_the_page_and_stops_at_its_ends() {
    // The gear page at the small frame: every item has a line of words, so ten of them are
    // taller than the page.
    let mut g = at(640, 480);
    let me = g.player.index();
    for item in Item::ALL {
        g.soc.goods[me].add(item, 1);
    }
    tap(&mut g, Key::Page(5));
    let items = gear_items(&g);
    assert!(items.len() >= 8);
    let last = *items.last().unwrap();
    assert!(row_at(&g, last).is_none(), "the list fits the page");
    let r = book_rect(&g);
    crate::side::mouse(&mut g, Mouse { x: r.x + r.w / 2, y: r.y + r.h / 2, over: true, ..Mouse::default() });
    assert_eq!(g.focus.row, items[0]);
    for (want, row) in items.iter().enumerate().take(4).skip(1) {
        g.wheel(-1);
        assert_eq!(g.focus.row, *row, "step {want}");
    }
    g.wheel(1);
    assert_eq!(g.focus.row, items[2]);
    for _ in 0..items.len() + 3 {
        g.wheel(-1);
    }
    assert_eq!(g.focus.row, last, "stops at the last item");
    assert!(row_at(&g, last).is_some(), "the page follows the row");
    for _ in 0..items.len() + 3 {
        g.wheel(1);
    }
    assert_eq!(g.focus.row, items[0]);
    // The same on the things page, where every row is an item.
    tap(&mut g, Key::Page(1));
    g.wheel(-1);
    g.wheel(-1);
    assert_eq!(g.focus.row, 2);
    // Off the book the wheel does not touch it.
    let (x, y) = (g.screen.world.x + 20, g.screen.world.y + 20);
    crate::side::mouse(&mut g, Mouse { x, y, over: true, ..Mouse::default() });
    g.wheel(-1);
    assert_eq!(g.focus.row, 2);
}

#[test]
fn the_map_shows_the_player_and_a_named_place_and_hides_places_not_learned_of() {
    for (w, h) in SIZES {
        let mut g = at(w, h);
        tap(&mut g, Key::Page(6));
        g.step();
        let m = model(&g).map;
        let here = g.player_tile();
        assert_eq!(m.you, (here.x, here.y));
        assert!(!m.places.is_empty(), "no place is known from the start square");
        let world = g.sim.world();
        for p in &m.places {
            assert!(p.name == "A house" || world.places.iter().any(|q| q.name == p.name && !p.name.is_empty()), "{}", p.name);
        }
        let first = &m.places[0];
        assert_eq!(model(&g).tab, 6);
        // A place far from the player is not on the map until the player has been near it.
        let far = world.places.iter().max_by_key(|p| p.entry.steps_to(here)).unwrap();
        if far.entry.steps_to(here) > SIGHT {
            assert!(!m.places.iter().any(|p| p.name == far.name), "{} is not learned of", far.name);
        }
        // The list of the page names the places, and a click on a row chooses it.
        let (x, y) = row_at(&g, 0).expect("the first place has a row");
        click_at(&mut g, x, y);
        assert_eq!(cursor(&g), Some(0));
        assert!(!first.name.is_empty());
    }
}

/// The side drawn as the game draws it, and the theme it was drawn with.
fn drawn(g: &Game) -> (platform::Frame, Theme) {
    let mut f = platform::Frame::new(g.screen.frame.w as usize, g.screen.frame.h as usize);
    crate::side::draw(&mut f, g);
    let colors: [platform::Rgb; 64] = std::array::from_fn(|i| f.palette[i]);
    let th = Theme::generate(g.sim.world().params.seed, &colors);
    (f, th)
}

/// The rows of the book rectangle taken by the map box (below the tabs, above the names).
fn map_zone(g: &Game) -> Rect {
    let r = book_rect(g);
    Rect::new(r.x, r.y + 24, r.w, (r.h - 24) * 62 / 100)
}

fn count(f: &platform::Frame, z: Rect, c: u8) -> usize {
    (z.y..z.y + z.h).flat_map(|y| (z.x..z.x + z.w).map(move |x| (x, y))).filter(|&(x, y)| f.pixels[y as usize * f.w + x as usize] == c).count()
}

#[test]
fn map_fills_the_box_with_the_town() {
    for (w, h) in SIZES {
        let mut g = at(w, h);
        tap(&mut g, Key::Page(6));
        g.step();
        let m = model(&g).map;
        let n = m.size.0;
        assert_eq!(m.streets.len() as i32, n * n);
        assert!(m.streets.iter().filter(|&&r| r).count() > 40, "the streets are in the model");
        let (f, th) = drawn(&g);
        let z = map_zone(&g);
        // The box: the extent of its ground colour in the zone.
        let (mut x0, mut x1, mut y0, mut y1) = (i32::MAX, 0, i32::MAX, 0);
        for y in z.y..z.y + z.h {
            for x in z.x..z.x + z.w {
                if f.pixels[y as usize * f.w + x as usize] == th.paper_dark {
                    (x0, x1, y0, y1) = (x0.min(x), x1.max(x), y0.min(y), y1.max(y));
                }
            }
        }
        // The box is as wide as the page allows (the zone's width less the page's margin),
        // whatever the size of the town, and square.
        let wide = x1 - x0 + 1;
        assert!(wide >= (z.w - 8).min(z.h) - 4, "the box is {wide} wide at {w}");
        assert!(y1 - y0 + 1 >= wide, "the box is {} tall at {w}", y1 - y0 + 1);
        // Streets and the box fill it: both inks are there in quantity.
        assert!(count(&f, z, th.paper_dark) > (n * n) as usize, "the town's ground fills the box");
    }
}

#[test]
fn map_click_chooses_the_place() {
    for (w, h) in SIZES {
        let mut g = at(w, h);
        tap(&mut g, Key::Page(6));
        g.step();
        let n = model(&g).map.places.len();
        assert!(n >= 2);
        let r = book_rect(&g);
        let zone = map_zone(&g);
        for want in [1, n - 1] {
            let found = (zone.y..zone.y + zone.h).flat_map(|y| (r.x..r.x + r.w).map(move |x| (x, y))).find(|&(x, y)| hit(&g, g.screen.frame, r, x, y).row == Some(want));
            let (x, y) = found.unwrap_or_else(|| panic!("place {want} is not on the map at {w}"));
            click_at(&mut g, x, y);
            assert_eq!(cursor(&g), Some(want), "at {w}");
        }
    }
}

#[test]
fn the_chosen_place_is_outlined() {
    for (w, h) in SIZES {
        let mut g = at(w, h);
        tap(&mut g, Key::Page(6));
        g.step();
        g.focus.row = 1;
        let z = map_zone(&g);
        let (f1, th) = drawn(&g);
        let outlined = count(&f1, z, th.accent);
        g.focus.row = 0;
        let (f0, _) = drawn(&g);
        assert_ne!(f0.pixels, f1.pixels, "the outline does not move with the row at {w}");
        // The world has the keys: no row is chosen, so no outline (only the dot and the ring remain).
        tap(&mut g, Key::Cancel);
        let (f2, _) = drawn(&g);
        assert!(outlined >= count(&f2, z, th.accent) + 8, "no outline at {w}: {outlined} against {}", count(&f2, z, th.accent));
    }
}
