//! The minimap: a small panel in the top right corner of the world area (never over the side dock) with the streets,
//! the places the player has learned of, the way to the followed paper's place and its ring, and the player's dot. It
//! reads the game and changes nothing of it; whether it is shown is view state (no hash): by default only while a
//! paper is followed, and `toggle` or a click on its small button sets it either way.
//!
//! U1 calls `draw` from `view::frame` (after the world, before the side) and the pointer route calls `click`; `M` is
//! the key of the map page, so the key for `toggle` is the lead's to choose.

use crate::game::Game;
use pane::model::Map;
use pane::{ButtonStyle, Font, FrameSurface, Input, Painter, Pointer, Rect, Theme, Ui};
use std::cell::Cell;

/// Pixels kept between the panel and the edge of the world area.
const MARGIN: i32 = 4;
/// The toggle button: its size.
const BUTTON: (i32, i32) = (22, 11);

thread_local! {
    /// `None`: shown while a paper is followed; `Some(on)`: the player's choice. View state, in no hash.
    static CHOICE: Cell<Option<bool>> = const { Cell::new(None) };
}

/// Whether the panel is drawn now.
pub(crate) fn shown(g: &Game) -> bool {
    CHOICE.with(Cell::get).unwrap_or(g.tracked.is_some())
}

/// Shows the panel if it is hidden and hides it if it is shown.
pub(crate) fn toggle(g: &Game) {
    let now = shown(g);
    CHOICE.with(|c| c.set(Some(!now)));
}

/// The panel's rectangle (the map itself) and the button's, in frame pixels; the button sits at the corner and the
/// panel under it, both inside the world area.
pub(crate) fn rects(world: Rect) -> (Rect, Rect) {
    let side = pane::widgets::mini_map_side(world);
    let button = Rect::new(world.x + world.w - MARGIN - BUTTON.0, world.y + MARGIN, BUTTON.0, BUTTON.1);
    let panel = Rect::new(world.x + world.w - MARGIN - side - 1, button.y + BUTTON.1 + 3, side, side);
    (panel, button)
}

/// The map the panel draws: every street, the learned places, the followed place's ring and the way to it.
pub(crate) fn model(g: &Game) -> Map {
    let world = g.sim.world();
    let here = g.room_place();
    let places = g
        .learned
        .iter()
        .map(|&id| {
            let p = world.place(id);
            let kind = format!("{:?}", p.kind);
            let name = if p.kind == world::PlaceKind::Home { "A house".to_string() } else { p.name.clone() };
            pane::model::MapPlace { name, kind, x: p.corner.x, y: p.corner.y, w: p.width, h: p.height, here: here == Some(id) }
        })
        .collect();
    let at = match here {
        Some(id) => world.place(id).entry,
        None => g.player_tile(),
    };
    let n = world.params.size as i32;
    let streets = (0..n * n).map(|i| world.map.get(world::Pos::new(i % n, i / n)) == world::Tile::Path).collect();
    let (marks, _) = crate::side::book::followed_mark(g);
    let to = g.tracked.and_then(|id| g.opportunities().into_iter().find(|o| o.id == id)).and_then(|op| g.author_place(&op));
    let route = to.map(|to| crate::side::book::route_to(g, at, world.place(to).entry)).unwrap_or_default();
    Map { size: (n, n), you: (at.x, at.y), places, streets, marks, note: String::new(), route }
}

/// Draws the button and, when shown, the panel, over the world area.
pub(crate) fn draw(frame: &mut platform::Frame, g: &Game) {
    let colors: [platform::Rgb; 64] = std::array::from_fn(|i| frame.palette[i]);
    let theme = Theme::generate(g.sim.world().params.seed, &colors);
    let font = Font::proportional();
    let pointer = if g.pointer.shown { Pointer { x: g.pointer.x, y: g.pointer.y, ..Default::default() } } else { Pointer { x: -1000, y: -1000, ..Default::default() } };
    let world = g.screen.world;
    let (panel, button) = rects(world);
    let on = shown(g);
    let model = on.then(|| model(g));
    let mut surface = FrameSurface::new(frame);
    let mut p = Painter::new(&mut surface);
    p.set_clip(world);
    if let Some(m) = &model {
        pane::widgets::mini_map(&mut p, &theme, panel, m);
    }
    let input = Input { pointer, nav: Vec::new() };
    let mut ui = Ui::docked(&mut p, &theme, &font, &input, world, false);
    ui.button_styled(button, "Map", if on { ButtonStyle::Primary } else { ButtonStyle::Quiet });
}

/// A left click at (x, y): true (and the panel toggled) when it fell on the small button.
pub(crate) fn click(g: &Game, x: i32, y: i32) -> bool {
    let (_, button) = rects(g.screen.world);
    let hit = button.contains(x, y);
    if hit {
        toggle(g);
    }
    hit
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game() -> Game {
        Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() }, 32)
    }

    #[test]
    fn the_panel_and_button_stay_inside_the_world_area_and_off_the_side() {
        let g = game();
        for (w, h) in [(960, 540), (640, 480)] {
            let screen = crate::screen::Screen::from_table_at(crate::screen::TABLE, w, h).unwrap();
            let (panel, button) = rects(screen.world);
            for r in [panel, button] {
                assert!(r.x >= screen.world.x && r.y >= screen.world.y && r.x + r.w <= screen.world.x + screen.world.w && r.y + r.h <= screen.world.y + screen.world.h, "{r:?} in {:?}", screen.world);
                assert!(r.x + r.w <= screen.side.x || r.x >= screen.side.x + screen.side.w || r.y + r.h <= screen.side.y || r.y >= screen.side.y + screen.side.h, "{r:?} is over the side {:?}", screen.side);
            }
            assert!(panel.y >= button.y + button.h, "the panel is under the button");
        }
        let _ = g;
    }

    #[test]
    fn it_is_shown_by_default_only_while_a_paper_is_followed_and_toggles_either_way() {
        let mut g = game();
        CHOICE.with(|c| c.set(None));
        assert!(!shown(&g));
        toggle(&g);
        assert!(shown(&g));
        toggle(&g);
        assert!(!shown(&g));
        CHOICE.with(|c| c.set(None));
        g.tracked = Some(town::opportunity::OpportunityId(1));
        assert!(shown(&g), "a followed paper shows the panel");
        let (_, button) = rects(g.screen.world);
        assert!(click(&g, button.x + 2, button.y + 2) && !shown(&g), "the button hides it");
        assert!(!click(&g, button.x - 5, button.y - 5));
        CHOICE.with(|c| c.set(None));
    }

    #[test]
    fn the_model_has_every_street_and_only_the_learned_places() {
        let mut g = game();
        g.learned.clear();
        let m = model(&g);
        let n = g.sim.world().params.size as i32;
        assert_eq!(m.size, (n, n));
        assert_eq!(m.streets.len() as i32, n * n, "streets are there with the Map page closed");
        assert!(m.streets.iter().any(|&s| s));
        assert!(m.places.is_empty() && m.marks.is_empty() && m.route.is_empty());
        let id = g.sim.world().places[0].id;
        g.learned.push(id);
        assert_eq!(model(&g).places.len(), 1);
    }
}
