//! The regions of the frame: the whole of it, the world drawn in it, and the
//! player's side. Every layer that belongs to the world is placed inside
//! `world`; the camera centres the player in it and the pointer is turned
//! from frame pixels into world pixels through it.

use pane::Rect;
use std::cell::RefCell;
use std::rc::Rc;

/// The game's layout table: the world and the side above, the chat in a dock along the
/// foot of the window, 15 % of its height and its full width (owner decision 2026-12-14).
pub(crate) const TABLE: &str = pane::layout::DOCKED;

/// How the side and the world share the frame (`--layout side|full|overlay`; docs/gameplay.md,
/// packet 1G7). `Side` is the game's own: the side beside the world, which V folds away.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) enum Layout {
    #[default]
    Side,
    /// The world takes the whole width; a one-line status bar on top; the side comes over it by key.
    Full,
    /// The world takes the whole frame; nothing stays but the hint line; the side and the chat come over it when used.
    Overlay,
}

/// The frame and the regions cut from it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Screen {
    pub frame: Rect,
    pub world: Rect,
    pub side: Rect,
    /// The chat's dock, when the table has one: where the chat lines are read.
    pub dock: Option<Rect>,
    /// The layout table the rectangles were solved from. The side solves it again for
    /// its own widgets.
    pub table: &'static str,
    pub layout: Layout,
    /// The side is not on show: it has no area and nothing is drawn or hit there.
    pub hidden: bool,
    /// Pixels of the world to a pixel of the frame, each way, at a zoom of one (decision 434).
    pub fine: i32,
}

impl Screen {
    /// The default table (`TABLE`) at the platform's default frame size. A
    /// starting value; the frame loop and the shots solve the screen at their frame's size.
    pub fn split() -> Screen {
        Screen::from_table_at(TABLE, platform::DEFAULT_W as i32, platform::DEFAULT_H as i32)
            .expect("the default table places the world and the side")
    }

    /// Rectangles solved from a layout table at the default frame size.
    #[cfg(test)]
    pub fn from_table(table: &'static str) -> Result<Screen, String> {
        Screen::from_table_at(table, platform::DEFAULT_W as i32, platform::DEFAULT_H as i32)
    }

    /// Rectangles solved from a layout table (`pane::layout`) at a frame of `w` by `h`.
    /// The table must place a node `world` and a node `side`, each with a size.
    pub fn from_table_at(table: &'static str, w: i32, h: i32) -> Result<Screen, String> {
        let frame = Rect::new(0, 0, w.max(1), h.max(1));
        let placed = solve(table, frame)?;
        let world = pane::layout::find(&placed, "world").ok_or("the table places no 'world'")?.rect;
        let side = pane::layout::find(&placed, "side").ok_or("the table places no 'side'")?.rect;
        if world.w <= 0 || world.h <= 0 {
            return Err("the world has no size".to_string());
        }
        if side.w <= 0 || side.h <= 0 {
            return Err("the side has no size".to_string());
        }
        let dock = pane::layout::find(&placed, "dock").map(|p| p.rect).filter(|r| r.w > 0 && r.h > 0);
        Ok(Screen { frame, world, side, dock, table, layout: Layout::Side, hidden: false, fine: 1 })
    }

    /// The same table solved again for a frame of `w` by `h`; the default table if this
    /// one no longer fits, and this screen unchanged if neither does.
    pub fn at(self, w: i32, h: i32) -> Screen {
        if (self.frame.w, self.frame.h) == (w, h) {
            return self;
        }
        Screen::from_table_at(self.table, w, h)
            .or_else(|_| Screen::from_table_at(TABLE, w, h))
            .map_or(self, |s| s.shaped(self.layout).finer(self.fine))
    }

    /// The same screen with the world drawn `fine` times finer than the interface.
    pub fn finer(mut self, fine: i32) -> Screen {
        self.fine = fine.max(1);
        self
    }

    /// The same screen in another layout: `Full` and `Overlay` widen the world under the side
    /// (`Full` keeps the dock's strip free, `Overlay` takes the whole frame).
    pub fn shaped(mut self, layout: Layout) -> Screen {
        self.layout = layout;
        match layout {
            Layout::Side => {}
            Layout::Full => self.world.w = self.frame.w,
            Layout::Overlay => self.world = self.frame,
        }
        self
    }

    /// The screen with the side on show or not. Hidden, the side has no area; in `Side` the
    /// world then takes its width. Solved afresh every frame from the chosen screen.
    pub fn viewed(mut self, hidden: bool) -> Screen {
        self.hidden = hidden;
        if hidden {
            self.side = Rect::new(self.frame.w, 0, 0, 0);
            self.world.w = self.frame.w;
        }
        self
    }
}

/// Every node of a layout table placed in the frame, with no gap between siblings, so
/// that the world and the side meet and add up to the frame.
pub(crate) fn solve(table: &str, frame: Rect) -> Result<Vec<pane::layout::Placed>, String> {
    Ok(pane::layout::solve(&*parsed(table)?, frame, 0))
}

/// How many parsed tables are kept: the game has one, a few layouts and tests have more.
const TABLES: usize = 8;

thread_local! {
    /// The tables parsed, by their text: every draw, card, click and wheel solves one again.
    static PARSED: RefCell<Vec<(String, Rc<pane::layout::Node>)>> = const { RefCell::new(Vec::new()) };
}

/// The tree of a layout table, parsed once for a text. A table that does not parse is not kept.
fn parsed(table: &str) -> Result<Rc<pane::layout::Node>, String> {
    PARSED.with(|kept| {
        let mut kept = kept.borrow_mut();
        if let Some((_, node)) = kept.iter().find(|k| k.0 == table) {
            return Ok(node.clone());
        }
        let node = Rc::new(pane::layout::parse(table)?);
        if kept.len() >= TABLES {
            kept.remove(0);
        }
        kept.push((table.to_string(), node.clone()));
        Ok(node)
    })
}

/// The most the chat's box takes while the player types, as a share of the frame's height (owner
/// request, chat plan U6). It grows upward from the dock over the foot of the world and the side.
pub(crate) const OPEN_PERCENT: i32 = 35;

/// The rectangle the open chat fills: as high as its lines and its input row need (`want`), at
/// least the resting dock (`least`) and at most `OPEN_PERCENT` of the frame, the full width, on the
/// foot. Draw-only: the table's dock (`Screen::dock`) and the simulation are not changed by it.
pub(crate) fn open_chat(frame: Rect, least: i32, want: i32) -> Rect {
    let most = frame.h * OPEN_PERCENT / 100;
    let h = want.max(least).min(most.max(least));
    Rect::new(frame.x, frame.y + frame.h - h, frame.w, h)
}

/// A rectangle as the drawing code passes it: (x, y, w, h).
pub(crate) fn tuple(r: Rect) -> (i32, i32, i32, i32) {
    (r.x, r.y, r.w, r.h)
}

/// A frame of the size `Screen::split` and `Screen::from_table` are solved at.
#[cfg(test)]
pub(crate) fn test_frame() -> platform::Frame {
    platform::Frame::new(platform::DEFAULT_W, platform::DEFAULT_H)
}

#[cfg(test)]
mod tests {
    use super::*;
    use platform::{DEFAULT_H, DEFAULT_W};

    #[test]
    fn a_table_is_parsed_once_for_its_text() {
        let text = String::from("root = row world:61 side:39");
        let first = parsed(&text).unwrap();
        assert!(Rc::ptr_eq(&first, &parsed("root = row world:61 side:39").unwrap()));
        assert!(!Rc::ptr_eq(&first, &parsed("root = row world:62 side:38").unwrap()));
        assert!(parsed("nonsense").is_err() && parsed("nonsense").is_err());
    }

    #[test]
    fn the_default_screen_is_the_split_at_the_default_frame() {
        let s = Screen::split();
        assert_eq!((s.frame.w, s.frame.h), (DEFAULT_W as i32, DEFAULT_H as i32));
        assert_eq!(s.world.w + s.side.w, s.frame.w);
        assert!(s.side.w > 0);
    }

    #[test]
    fn the_screen_is_solved_again_at_another_size_and_keeps_its_choice() {
        let split = Screen::from_table_at(TABLE, 640, 480).unwrap();
        for (w, h) in [(640, 480), (960, 540), (1280, 720), (1920, 1080), (1366, 768)] {
            let s = split.at(w, h);
            assert_eq!(s, Screen::from_table_at(TABLE, w, h).unwrap());
            assert!((s.world.w - w * 60 / 100).abs() <= 1, "{w}: world {}", s.world.w);
            let dock = s.dock.expect("the table has a dock");
            assert_eq!((s.world.h, s.side.x + s.side.w, s.side.h), (h - dock.h, w, h - dock.h));
            // The dock: 15 % of the height (within a pixel), the full width, along the foot.
            assert!((dock.h - h * 15 / 100).abs() <= 1, "{h}: dock {}", dock.h);
            assert_eq!((dock.x, dock.w, dock.y + dock.h), (0, w, h));
        }
    }

    #[test]
    fn the_dock_is_fifteen_percent_at_640x480_and_960x540() {
        for (w, h, dock) in [(640, 480, 72), (960, 540, 81)] {
            let s = Screen::from_table_at(TABLE, w, h).unwrap();
            assert!((s.dock.unwrap().h - dock).abs() <= 1, "{w}x{h}");
        }
    }

    #[test]
    fn the_open_chat_is_as_high_as_its_lines_between_the_dock_and_thirty_five_percent() {
        for (w, h) in [(640, 480), (960, 540), (1280, 720)] {
            let s = Screen::from_table_at(TABLE, w, h).unwrap();
            let dock = s.dock.unwrap();
            let most = h * 35 / 100;
            // Few lines: the box is the dock's height, so that it folds and unfolds in place.
            let few = open_chat(s.frame, dock.h, 10);
            assert_eq!((few.x, few.w, few.y + few.h, few.h), (0, w, h, dock.h), "{w}x{h}");
            // Lines that fit between the two: the box is exactly as high as they are.
            let mid = open_chat(s.frame, dock.h, dock.h + 5);
            assert_eq!(mid.h, dock.h + 5, "{w}x{h}");
            // Many lines: the box stops at 35 percent of the frame.
            let many = open_chat(s.frame, dock.h, 10_000);
            assert_eq!((many.h, many.y + many.h), (most, h), "{w}x{h}");
            assert!(many.contains(dock.x, dock.y) && many.contains(dock.x + dock.w - 1, dock.y + dock.h - 1), "{w}x{h}");
            assert!(many.y < s.side.y + s.side.h, "the box starts within the side and the world");
        }
    }

    #[test]
    fn a_table_cuts_the_world_and_the_side() {
        let s = Screen::from_table("root = row world:60 side:40").unwrap();
        let w = DEFAULT_W as i32;
        assert_eq!(s.world, Rect::new(0, 0, w * 60 / 100, DEFAULT_H as i32));
        assert_eq!(s.side.x, s.world.w);
        assert_eq!(s.world.w + s.side.w, w);
        assert!(Screen::from_table("root = row side:40 other:60").is_err());
        assert!(Screen::from_table("root = row world:60 other:40").is_err(), "a table must place the side");
        assert!(Screen::from_table("nonsense").is_err());
    }

    use crate::bubbles::{Band, Talk};
    use crate::game::{Game, Target};
    use crate::pointer::Goal;
    use kernel::PersonId;
    use present::canvas::Canvas;
    use world::{Gist, Params, Who};

    /// The world on the left six tenths, and the same on the right.
    const LEFT: &str = "root = row world:60 side:40";
    const RIGHT: &str = "root = row side:40 world:60";

    /// The demo town at noon.
    fn noon() -> Game {
        let mut g = Game::new(&Params { seed: 1, size: 44, people: 16, ..Params::default() });
        g.sim.advance(6 * 3600);
        g
    }

    fn outdoors(g: &Game) -> Vec<PersonId> {
        (0..g.player.0).map(PersonId).filter(|p| g.sim.bodies()[p.index()].inside().is_none()).collect()
    }

    fn within(v: Rect, (x, y, w, h): (i32, i32, i32, i32)) -> bool {
        x >= v.x && y >= v.y && x + w <= v.x + v.w && y + h <= v.y + v.h
    }

    /// Frame sizes the game is tried at: the old one, the default, and two larger.
    const SIZES: [(i32, i32); 4] = [(640, 480), (960, 540), (1280, 720), (1920, 1080)];

    #[test]
    fn the_overlays_are_placed_inside_the_world() {
        let mut frame = test_frame();
        let c = Canvas::new(&mut frame);
        let long = "The keeper of the store turns you away: the shelves are empty and the cart from the valley has not come since the snow began to fall.";
        for ((fw, fh), table) in SIZES.into_iter().flat_map(|s| [LEFT, RIGHT, TABLE].map(|t| (s, t))) {
            let mut g = noon();
            g.screen = Screen::from_table_at(table, fw, fh).unwrap();
            let v = g.screen.world;
            // The world is six tenths of the frame's width, within a pixel; the side is the rest.
            assert!((v.w - fw * 60 / 100).abs() <= 1, "{fw}x{fh} {table}: world {}", v.w);
            assert_eq!((v.w + g.screen.side.w, v.h + g.screen.dock.map_or(0, |d| d.h)), (fw, fh));
            assert_eq!(v.intersect(g.screen.side).w * v.intersect(g.screen.side).h, 0);
            let (_, toast) = crate::view::toast_layout(&c, v, long);
            assert!(within(v, toast), "toast {toast:?} in {v:?}");
            for who in outdoors(&g).into_iter().take(4) {
                let (r, ..) = crate::view::offer_layout(&g, Target::Person(who));
                assert!(within(v, r), "offers {r:?} in {v:?}");
            }
            // A bubble over a speaker at either edge, or beyond it, stays in the world.
            for x in [v.x - 40, v.x + 3, v.x + v.w / 2, v.x + v.w - 3, v.x + v.w + 40] {
                for y in [v.y + 10, v.y + v.h / 2, v.y + v.h + 20] {
                    let r = present::ui::bubble_rect_in(&c, tuple(v), x, y, long);
                    assert!(within(v, r), "bubble {r:?} in {v:?}");
                }
            }
            let label = crate::hover::label_at(v, v.x + v.w - 5, v.y + v.h - 5, 120);
            assert!(within(v, (label.0, label.1, 120, 16)));
            let s = crate::winter_view::spot(crate::winter_view::area(&g));
            let (top, h) = crate::winter_view::PANEL;
            let area = crate::winter_view::area(&g);
            assert!(within(area, (s.x, s.y + top, s.w, h)));
        }
    }

    /// R2: the frame's size decides nothing the character knows or the town does.
    #[test]
    fn the_same_script_gives_the_same_digest_at_every_frame_size() {
        let script = "Right:40,Down:20,Wait:300,Left:30,choose:Ask,choose:Share,choose:Wait,choose:Dawn,choose:Finish";
        let args: Vec<String> = ["--seed", "2", "--demo", "evening", "--scenario", script].iter().map(|a| a.to_string()).collect();
        let o = crate::parse_options(&args);
        let digest = |s: Screen| crate::try_play_in(&o, s).expect("scripted play").winter_summary();
        let first = digest(Screen::from_table_at(TABLE, 640, 480).unwrap());
        assert!(!first.is_empty());
        for (w, h) in [(960, 540), (1280, 720)] {
            assert_eq!(digest(Screen::from_table_at(TABLE, w, h).unwrap()), first, "{w}x{h}");
        }
        assert_eq!(digest(Screen::from_table_at(RIGHT, 1280, 720).unwrap()), first, "the side on the left");
    }

    #[test]
    fn the_player_stands_in_the_middle_of_the_world() {
        let mut g = noon();
        for table in [LEFT, RIGHT] {
            g.screen = Screen::from_table(table).unwrap();
            crate::view::settle(&mut g);
            let v = g.screen.world;
            let (x, y) = crate::view::project::spot_px(&g, g.spot(), 0).expect("the player is in the picture");
            assert!((x - v.x - v.w / 2).abs() <= v.w / 8 && (y - v.y - v.h / 2).abs() <= v.h / 5, "{table}: {x},{y} in {v:?}");
        }
    }

    #[test]
    fn a_click_at_a_person_finds_them_in_a_narrow_world() {
        use crate::view::project;
        let mut g = noon();
        g.screen = Screen::from_table(RIGHT).unwrap();
        let v = g.screen.world;
        let (mut found, mut asked) = (0, 0);
        for who in outdoors(&g).into_iter().take(6) {
            let (fx, fy) = g.feet(who);
            g.teleport(sim::Floor::Out, fx + world::built::UNIT, fy + 2 * world::built::UNIT);
            crate::view::settle(&mut g);
            let (sx, sy) = project::spot_px(&g, g.spot_of(who), 90).expect("inside the world");
            asked += 1;
            found += u32::from(project::pick(&g, sx, sy) == Some(Goal::Person(who)));
            assert_eq!(project::pick(&g, v.x - 1, sy), None);
            assert_eq!(project::pick(&g, v.x + v.w, sy), None);
        }
        // Two people may stand on one spot, or behind a house; most are found.
        assert!(found * 3 >= asked * 2, "{found} of {asked}");
    }

    #[test]
    fn hearing_goes_by_tiles_not_by_where_the_world_is_drawn() {
        let mut g = noon();
        g.observing = true;
        let out = outdoors(&g);
        let (a, b) = (out[0], out[1]);
        let claim = Gist::new("Flee").agent(Who::Someone);
        let talk = Talk { speaker: a, other: b, claim: overmind::claim_of(&claim), sentence: String::new(), born: 0, until: 1, began: g.sim.now(), mark: 0, event: None, caught: Band::Out };
        let at = g.tile_of(a);
        let mut bands = Vec::new();
        for d in [0, 2, 4, 6, 9, 12, 16, 24] {
            g.stand_on(world::Pos::new(at.x + d, at.y));
            g.screen = Screen::split();
            let want = g.band(&talk);
            for table in [LEFT, RIGHT, "root = column world:50 side:50"] {
                g.screen = Screen::from_table(table).unwrap();
                assert_eq!(g.band(&talk), want, "{d} tiles away, {table}");
            }
            bands.push(want);
        }
        bands.dedup();
        assert!(bands.len() >= 2, "{bands:?}");
    }

    /// Draws the street with the world on the left six tenths and the side
    /// left blank, to `D:\Temp\view-pkt-shots\world-60.bmp`.
    #[test]
    #[ignore]
    fn write_a_picture_of_the_narrow_world() {
        let mut g = noon();
        g.screen = Screen::from_table(LEFT).unwrap();
        let who = outdoors(&g)[0];
        let (fx, fy) = g.feet(who);
        g.teleport(sim::Floor::Out, fx + world::built::UNIT, fy + 2 * world::built::UNIT);
        crate::view::settle(&mut g);
        g.toast = Some(("A toast that is long enough to wrap inside the world and not past it.".to_string(), u64::MAX));
        g.bubbles.push(crate::game::Bubble { who, text: "A bubble near the edge of the world, kept inside it.".to_string(), until: u64::MAX });
        let mut frame = test_frame();
        present::palette::apply(&present::palette::PALETTES[0], &mut frame);
        let mut c = Canvas::new(&mut frame);
        crate::view::game(&mut c, &g);
        let s = g.screen.side;
        c.fill(s.x, s.y, s.w, s.h, present::palette::SHADE);
        std::fs::create_dir_all("D:/Temp/view-pkt-shots").unwrap();
        std::fs::write("D:/Temp/view-pkt-shots/world-60.bmp", crate::shot::bmp(&frame)).unwrap();
    }
}
