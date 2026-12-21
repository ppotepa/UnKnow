//! What the book is given besides its words: item rows for the things page (the item's art, a stat line, a tooltip
//! with the pack's description) and the You page for the self tab (the player's portrait at a size the player picks,
//! with what is in hand and on the body drawn on it). The things rows keep the order of `Game::inventory`, so a
//! click answers the same index as before.

use crate::figures;
use crate::game::Game;
use pane::model::ItemRow;
use pane::widgets::{you_size_after, BookExtras, YouModel, YOU_SIZES};
use std::cell::Cell;
use town::item_words::ItemWords;

thread_local! {
    /// The index into `YOU_SIZES` the You page shows. View state, in no hash: 1 is 72 px.
    static SIZE: Cell<usize> = const { Cell::new(1) };
}

thread_local! {
    /// Whether the You page shows the face (cropped and enlarged). View state, in no hash.
    static FACE: Cell<bool> = const { Cell::new(false) };
}

/// Whether the You page shows the face now.
pub(crate) fn face() -> bool {
    FACE.with(Cell::get)
}

/// The index of the size the You page shows now.
pub(crate) fn you_size() -> usize {
    SIZE.with(Cell::get)
}

/// Moves the You page's size by `step` (-1 smaller, +1 larger, 0 none), inside `YOU_SIZES`.
pub(crate) fn step_you_size(step: i8) {
    if step != 0 {
        SIZE.with(|s| s.set(you_size_after(s.get(), step)));
    }
}

/// The rows of the things page, one for each item carried, in the order of `Game::inventory`.
pub(crate) fn rows(g: &Game) -> Vec<ItemRow> {
    let held = g.soc.goods[g.player.index()];
    g.inventory()
        .into_iter()
        .map(|(item, n)| {
            let on = held.wielded == Some(item) || held.worn == Some(item);
            let stat = item.stat_line();
            let tip = match item.blurb() {
                Some(b) => format!("{}: {b}. {stat}", item.name()),
                None => format!("{}: {stat}", item.name()),
            };
            ItemRow { item: item as u8, head: format!("{n} x {}{}", item.name(), if on { "  (on)" } else { "" }), stat, tip }
        })
        .collect()
}

/// The You page: the player's portrait at the chosen size, wearing what the player wears and holding what they hold
/// (the art crate draws both from the same description as the figure in the street), and the words of it.
pub(crate) fn you(g: &Game) -> YouModel {
    let size = you_size();
    let who = figures::of(g, g.player);
    let held = g.soc.goods[g.player.index()];
    let lines = vec![
        format!("You are {}.", super::status::health_word(g.soc.health[g.player.index()])),
        format!("In hand: {}.", held.wielded.map_or("nothing", |i| i.name())),
        format!("Worn on the body: {}.", held.worn.map_or("nothing", |i| i.name())),
    ];
    YouModel { portrait: figures::bust(&who, figures::seed_of(g.player), YOU_SIZES[size]), size, lines, face: face() }
}

/// What the book is drawn with: item rows on the things tab, the You page on the self tab; the other tabs get
/// nothing, so the portrait and the rows are made only when their page is open.
pub(crate) fn extras(g: &Game) -> BookExtras {
    let tab = super::book::tab(g);
    BookExtras { rows: if tab == 1 { rows(g) } else { Vec::new() }, you: (tab == 0).then(|| you(g)), step: Cell::new(0), face_flip: Cell::new(false) }
}

/// Applies what the book's click pass found: a click on the You page's smaller or larger button moves the size.
/// Call it with the extras the click was drawn with, and only for the click's own pass.
pub(crate) fn settle(e: &BookExtras) {
    step_you_size(e.step.get());
    if e.face_flip.get() {
        FACE.with(|f| f.set(!f.get()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use world::items::Item;

    fn game() -> Game {
        Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() }, 32)
    }

    #[test]
    fn a_row_has_the_stat_line_and_the_description_of_its_item() {
        let mut g = game();
        g.soc.goods[g.player.index()].add(Item::Spear, 1);
        g.soc.goods[g.player.index()].wielded = Some(Item::Spear);
        let rows = rows(&g);
        assert_eq!(rows.len(), g.inventory().len(), "one row for each thing carried, in its order");
        let i = g.inventory().iter().position(|&(it, _)| it == Item::Spear).unwrap();
        assert!(rows[i].head.ends_with("(on)"), "{}", rows[i].head);
        assert_eq!(rows[i].stat, Item::Spear.stat_line());
        assert!(rows[i].stat.starts_with("Weapon: wield in the hand, attack +"), "{}", rows[i].stat);
        assert!(rows[i].tip.contains("a long pole with a sharp tip"), "{}", rows[i].tip);
        assert_eq!(rows[i].item, Item::Spear as u8);
        for r in &rows {
            assert!(!r.tip.is_empty() && !r.stat.is_empty());
        }
    }

    #[test]
    fn the_you_page_shows_the_portrait_at_the_chosen_size_with_the_items_on_it() {
        let mut g = game();
        step_you_size(-5);
        assert_eq!(you_size(), 0);
        let bare = you(&g);
        assert_eq!((bare.portrait.w, bare.portrait.px.len() as i32), (48, 48 * 48));
        step_you_size(1);
        step_you_size(1);
        step_you_size(1);
        assert_eq!(you_size(), 2, "the size stops at the largest");
        assert_eq!(you(&g).portrait.w, 96);
        step_you_size(-1);
        assert_eq!(you(&g).portrait.w, 72);
        // What the player holds and wears is on the portrait and in the words.
        g.soc.goods[g.player.index()].add(Item::Spear, 1);
        g.soc.goods[g.player.index()].wielded = Some(Item::Spear);
        let armed = you(&g);
        assert_ne!(armed.portrait, you(&game()).portrait);
        assert!(armed.lines.iter().any(|l| l.contains("In hand: spear")), "{:?}", armed.lines);
    }

    #[test]
    fn extras_are_made_only_for_the_tab_that_shows_them() {
        let mut g = game();
        crate::side::book::open_tab(&mut g, 1);
        let e = extras(&g);
        assert!(e.you.is_none() && e.rows.len() == g.inventory().len());
        crate::side::book::open_tab(&mut g, 0);
        let e = extras(&g);
        assert!(e.you.is_some() && e.rows.is_empty());
        crate::side::book::open_tab(&mut g, 2);
        let e = extras(&g);
        assert!(e.you.is_none() && e.rows.is_empty());
    }

    #[test]
    fn a_face_click_flips_the_face_and_a_size_step_still_applies() {
        let e = BookExtras::default();
        e.face_flip.set(true);
        e.step.set(1);
        let (before, size) = (face(), you_size());
        settle(&e);
        assert_eq!(face(), !before);
        assert_eq!(you_size(), you_size_after(size, 1));
        settle(&BookExtras::default());
        assert_eq!(face(), !before, "no click, no flip");
    }
}
