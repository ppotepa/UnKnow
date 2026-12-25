//! The minimap: a small panel in the top right corner of the world area (never over the side dock) with the streets,
//! the places the player has learned of, the way to the followed paper's place and its ring, and the player's dot. In a
//! building it is the plan of the level: rooms, doorways, stairs, the player and the camera they are seen from. It
//! reads the game and changes nothing of it; whether it is shown is view state (no hash): by default only while a
//! paper is followed, and `toggle` or a click on its small button sets it either way.
//!
//! U1 calls `draw` from `view::frame` (after the world, before the side) and the pointer route calls `click`; `M` is
//! the key of the map page, so the key for `toggle` is the lead's to choose.

use crate::game::Game;
use pane::model::Map;
use pane::{ButtonStyle, Font, FrameSurface, Input, Painter, Pointer, Rect, Theme, Ui};
use std::cell::{Cell, RefCell};

/// Pixels kept between the panel and the edge of the world area.
const MARGIN: i32 = 4;
/// The toggle button: its size.
const BUTTON: (i32, i32) = (22, 11);

thread_local! {
    /// `None`: shown while a paper is followed; `Some(on)`: the player's choice. View state, in no hash.
    static CHOICE: Cell<Option<bool>> = const { Cell::new(None) };
    /// The map last built, for its still part. View state, in no hash.
    static STILL: RefCell<Option<Still>> = const { RefCell::new(None) };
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

/// The box of the panel while it is shown, which bubbles, the card and the prompt keep clear of.
pub(crate) fn covers(g: &Game) -> Option<(i32, i32, i32, i32)> {
    let p = rects(g.screen.world).0;
    shown(g).then_some((p.x, p.y, p.w, p.h))
}

/// The map the panel draws: every street, the learned places, the followed place's ring and the way to it.
/// The frame reads it in place (`with_model`); tests take it whole.
#[cfg(test)]
pub(crate) fn model(g: &Game) -> Map {
    with_model(g, Map::clone)
}

/// What the still part of the map, its streets and names, is made from.
struct Still {
    seed: u64,
    /// The number of the map as it is (`mark_of`): a tree felled or a road laid changes it.
    mark: u64,
    learned: Vec<kernel::PlaceId>,
    map: Map,
}

/// A number for the map as it is, as the stage marks it (`view::stage`).
fn mark_of(map: &world::Map) -> u64 {
    let mut h = 0xCBF2_9CE4_8422_2325u64;
    for y in 0..map.size() {
        for x in 0..map.size() {
            h = (h ^ map.get(world::Pos::new(x, y)) as u64).wrapping_mul(0x0000_0100_0000_01B3);
        }
    }
    h
}

/// Runs `f` on the map of now. The streets and the names are built again only when the world, its
/// map or what the player has learned changes; where the player is and is going, every time.
pub(crate) fn with_model<R>(g: &Game, f: impl FnOnce(&Map) -> R) -> R {
    let world = g.sim.world();
    let here = g.room_place();
    let (seed, mark, n) = (world.params.seed, mark_of(&world.map), world.params.size as i32);
    STILL.with(|still| {
        let mut still = still.borrow_mut();
        let fresh = still.as_ref().is_some_and(|s| s.seed == seed && s.mark == mark && s.map.size == (n, n) && s.learned == g.learned);
        if !fresh {
            let places = g
                .learned
                .iter()
                .map(|&id| {
                    let p = world.place(id);
                    let kind = format!("{:?}", p.kind);
                    let name = if p.kind == world::PlaceKind::Home { "A house".to_string() } else { p.name.clone() };
                    pane::model::MapPlace { name, kind, x: p.corner.x, y: p.corner.y, w: p.width, h: p.height, here: false }
                })
                .collect();
            let streets = (0..n * n).map(|i| world.map.get(world::Pos::new(i % n, i / n)) == world::Tile::Path).collect();
            let map = Map { size: (n, n), places, streets, ..Map::default() };
            *still = Some(Still { seed, mark, learned: g.learned.clone(), map });
        }
        let s = still.as_mut().expect("the still part was just made");
        for (place, &id) in s.map.places.iter_mut().zip(&s.learned) {
            place.here = here == Some(id);
        }
        let at = match here {
            Some(id) => world.place(id).entry,
            None => g.player_tile(),
        };
        s.map.you = (at.x, at.y);
        s.map.marks = crate::side::book::followed_mark(g).0;
        let to = g.tracked.and_then(|id| g.opportunities().into_iter().find(|o| o.id == id)).and_then(|op| g.author_place(&op));
        s.map.route = to.map(|to| crate::side::book::route_to(g, at, world.place(to).entry)).unwrap_or_default();
        f(&s.map)
    })
}

/// The height of the line under a plan that names its level.
const NAME: i32 = 11;

/// The plan of a level as the panel draws it, in units of a position.
pub(crate) struct Plan {
    /// What the level takes, walls and all.
    pub(crate) cells: world::built::Rect,
    pub(crate) rooms: Vec<world::built::Rect>,
    /// The doorways of the level, the outer door among them.
    pub(crate) doors: Vec<world::built::Rect>,
    /// The stairs and the hatch.
    pub(crate) stairs: Vec<world::built::Rect>,
    pub(crate) you: (i32, i32),
    /// Where the camera of the picture stands.
    pub(crate) eye: Option<(i32, i32)>,
    pub(crate) name: &'static str,
}

/// What a level is called.
pub(crate) fn level_name(nr: i8) -> &'static str {
    match nr {
        ..=-1 => "Cellar",
        0 => "Ground",
        1 => "Upstairs",
        2.. => "Attic",
    }
}

/// The plan of the level the player is on; none out of doors.
pub(crate) fn plan(g: &Game) -> Option<Plan> {
    use world::built::{FixtureKind, OpeningKind};
    let l = g.building()?.level(g.floor.level())?;
    Some(Plan {
        cells: l.cells.in_units(),
        rooms: l.rooms.iter().map(|r| r.cells.in_units()).collect(),
        doors: l.openings.iter().filter(|o| o.kind != OpeningKind::Window).map(|o| o.cells.in_units()).collect(),
        stairs: l.fixtures.iter().filter(|f| matches!(f.kind, FixtureKind::Stairs | FixtureKind::Hatch)).map(|f| f.floor).collect(),
        you: (g.x, g.y),
        eye: crate::view::camera_spot(g),
        name: level_name(l.nr),
    })
}

/// Draws a plan in the panel `r`, as large as fits, with the name of the level under it.
fn draw_plan(ui: &mut Ui, r: Rect, m: &Plan) {
    let t = *ui.theme;
    let map = Rect::new(r.x, r.y, r.w, r.h - NAME);
    let (w, h) = (m.cells.width().max(1), m.cells.height().max(1));
    // pixels for the longer way, over units
    let (over, under) = if w * map.h > h * map.w { (map.w - 4, w) } else { (map.h - 4, h) };
    let (x0, y0) = (map.x + (map.w - w * over / under) / 2, map.y + (map.h - h * over / under) / 2);
    let at = |(x, y): (i32, i32)| (x0 + (x - m.cells.x0) * over / under, y0 + (y - m.cells.y0) * over / under);
    let part = |b: world::built::Rect| {
        let ((ax, ay), (bx, by)) = (at((b.x0, b.y0)), at((b.x1, b.y1)));
        Rect::new(ax, ay, (bx - ax).max(1), (by - ay).max(1)).intersect(map)
    };
    ui.p.fill(r.inset(-1), t.frame);
    ui.p.fill(r, t.paper_dark);
    ui.p.fill(part(m.cells), t.ink);
    for &b in m.rooms.iter().chain(&m.doors) {
        ui.p.fill(part(b), t.paper);
    }
    for &b in &m.stairs {
        // treads across the longer way
        let s = part(b);
        for k in (0..s.w.max(s.h)).step_by(2) {
            ui.p.fill(if s.w > s.h { Rect::new(s.x + k, s.y, 1, s.h) } else { Rect::new(s.x, s.y + k, s.w, 1) }, t.frame);
        }
    }
    let (px, py) = at(m.you);
    if let Some(eye) = m.eye {
        // the line of sight, dotted, and the camera at its end
        let (ex, ey) = at(eye);
        let (ex, ey) = (ex.clamp(map.x + 1, map.x + map.w - 2), ey.clamp(map.y + 1, map.y + map.h - 2));
        let n = (px - ex).abs().max((py - ey).abs()).max(1);
        for k in (0..n).step_by(3) {
            ui.p.fill(Rect::new(ex + (px - ex) * k / n, ey + (py - ey) * k / n, 1, 1), t.accent);
        }
        ui.p.fill(Rect::new(ex - 1, ey - 1, 3, 3).intersect(map), t.accent);
    }
    ui.p.fill(Rect::new(px - 2, py - 2, 5, 5).intersect(map), t.ink);
    ui.p.fill(Rect::new(px - 1, py - 1, 3, 3).intersect(map), t.accent);
    ui.label(r.x + 3, r.y + r.h - NAME + 2, m.name, t.ink);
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
    let plan = if on { plan(g) } else { None };
    let mut surface = FrameSurface::new(frame);
    let mut p = Painter::new(&mut surface);
    p.set_clip(world);
    if on && plan.is_none() {
        with_model(g, |m| pane::widgets::mini_map(&mut p, &theme, panel, m));
    }
    let input = Input { pointer, nav: Vec::new() };
    let mut ui = Ui::docked(&mut p, &theme, &font, &input, world, false);
    if let Some(m) = &plan {
        draw_plan(&mut ui, panel, m);
    }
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
        Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() })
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
    fn in_a_building_the_panel_is_the_plan_of_the_level_with_the_player_and_the_camera_on_it() {
        let mut g = game();
        assert!(plan(&g).is_none(), "out of doors it is the map of the streets");
        let b = g.sim.world().built.iter().find(|b| b.levels.len() > 1).expect("a building of two levels").clone();
        for l in &b.levels {
            let r = l.rooms[0].cells;
            let (x, y) = world::built::Cell::new((r.x0 + r.x1) / 2, (r.y0 + r.y1) / 2).middle();
            g.teleport(sim::Floor::In { place: b.place, level: l.nr }, x, y);
            crate::view::settle(&mut g);
            let m = plan(&g).expect("the plan of the level");
            assert_eq!((m.rooms.len(), m.name), (l.rooms.len(), level_name(l.nr)));
            assert!(m.cells.holds(m.you.0, m.you.1), "the player is on it");
            assert!(m.eye.is_some(), "the camera of level {} is known", l.nr);
            assert!(!m.stairs.is_empty() || b.links_of(l.nr).next().is_none(), "level {} shows its stairs", l.nr);
        }
    }

    #[test]
    fn the_still_part_is_kept_until_the_map_or_what_is_learned_changes() {
        let mut g = game();
        g.learned.clear();
        let kept = |g: &Game| with_model(g, |m| (m.streets.as_ptr(), m.streets.clone(), m.places.len()));
        let first = kept(&g);
        assert_eq!(kept(&g).0, first.0, "not built again");
        g.learned.push(g.sim.world().places[0].id);
        assert_eq!(kept(&g).2, 1);
        // A road laid: the streets are read again.
        let map = &g.sim.world().map;
        let n = map.size();
        let p = (0..n * n).map(|i| world::Pos::new(i % n, i / n)).find(|&p| map.get(p) == world::Tile::Grass).expect("some grass");
        let mut terrain = world::terrain::Terrain::new(map.clone());
        terrain.apply(world::terrain::Edit::Road(p), 1).expect("a road");
        g.sim.set_terrain(&terrain);
        assert!(!first.1[(p.y * n + p.x) as usize] && kept(&g).1[(p.y * n + p.x) as usize]);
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
