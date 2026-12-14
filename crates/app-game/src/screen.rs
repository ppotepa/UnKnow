//! The regions of the frame: the whole of it, the world drawn in it, and the
//! player's side. Every layer that belongs to the world is placed inside
//! `world`; the camera centres the player in it and the pointer is turned
//! from frame pixels into world pixels through it.

use pane::Rect;
use platform::{SCREEN_H, SCREEN_W};

/// The frame and the two regions cut from it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Screen {
    pub frame: Rect,
    pub world: Rect,
    pub side: Rect,
    /// The layout table the rectangles were solved from; empty for the whole screen.
    /// The side solves it again for its own widgets.
    pub table: &'static str,
}

impl Screen {
    /// The world takes the whole frame and the side is empty: the game as it is today.
    pub fn whole() -> Screen {
        let frame = Rect::new(0, 0, SCREEN_W as i32, SCREEN_H as i32);
        Screen { frame, world: frame, side: Rect::new(frame.w, 0, 0, frame.h), table: "" }
    }

    /// Rectangles solved from a layout table (`pane::layout`) at the frame's size.
    /// The table must place a node `world`; a missing `side` is empty at the right edge.
    pub fn from_table(table: &'static str) -> Result<Screen, String> {
        let frame = Screen::whole().frame;
        let placed = solve(table, frame)?;
        let world = pane::layout::find(&placed, "world").ok_or("the table places no 'world'")?.rect;
        let side = pane::layout::find(&placed, "side").map_or(Rect::new(frame.w, 0, 0, frame.h), |p| p.rect);
        if world.w <= 0 || world.h <= 0 {
            return Err("the world has no size".to_string());
        }
        Ok(Screen { frame, world, side, table })
    }

    /// Whether a side is shown beside the world.
    pub fn has_side(&self) -> bool {
        self.side.w > 0 && self.side.h > 0
    }
}

/// Every node of a layout table placed in the frame, with no gap between siblings, so
/// that the world and the side meet and add up to the frame.
pub(crate) fn solve(table: &str, frame: Rect) -> Result<Vec<pane::layout::Placed>, String> {
    let root = pane::layout::parse(table)?;
    Ok(pane::layout::solve(&root, frame, 0))
}

/// A rectangle as the drawing code passes it: (x, y, w, h).
pub(crate) fn tuple(r: Rect) -> (i32, i32, i32, i32) {
    (r.x, r.y, r.w, r.h)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_whole_screen_is_the_world() {
        let s = Screen::whole();
        assert_eq!(s.world, s.frame);
        assert_eq!((s.frame.w, s.frame.h), (SCREEN_W as i32, SCREEN_H as i32));
        assert_eq!(s.side.w, 0);
    }

    #[test]
    fn a_table_cuts_the_world_and_the_side() {
        let s = Screen::from_table("root = row world:60 side:40").unwrap();
        let w = SCREEN_W as i32;
        assert_eq!(s.world, Rect::new(0, 0, w * 60 / 100, SCREEN_H as i32));
        assert_eq!(s.side.x, s.world.w);
        assert_eq!(s.world.w + s.side.w, w);
        assert!(Screen::from_table("root = row side:40 other:60").is_err());
        assert!(Screen::from_table("nonsense").is_err());
    }

    use crate::bubbles::{Band, Talk};
    use crate::game::{Game, Target};
    use crate::pointer::Goal;
    use kernel::PersonId;
    use present::canvas::Canvas;
    use world::{Frame, Params, Ref, Verb};

    /// The world on the left six tenths, and the same on the right.
    const LEFT: &str = "root = row world:60 side:40";
    const RIGHT: &str = "root = row side:40 world:60";

    /// The demo town at noon.
    fn noon() -> Game {
        let mut g = Game::new(&Params { seed: 1, size: 44, people: 16 }, 32);
        g.sim.advance(6 * 3600);
        g
    }

    fn outdoors(g: &Game) -> Vec<PersonId> {
        (0..g.player.0).map(PersonId).filter(|p| g.sim.bodies()[p.index()].inside.is_none()).collect()
    }

    fn within(v: Rect, (x, y, w, h): (i32, i32, i32, i32)) -> bool {
        x >= v.x && y >= v.y && x + w <= v.x + v.w && y + h <= v.y + v.h
    }

    #[test]
    fn the_overlays_are_placed_inside_the_world() {
        let mut frame = platform::Frame::new();
        let c = Canvas::new(&mut frame);
        let long = "The keeper of the store turns you away: the shelves are empty and the cart from the valley has not come since the snow began to fall.";
        for table in [LEFT, RIGHT] {
            let mut g = noon();
            g.screen = Screen::from_table(table).unwrap();
            let v = g.screen.world;
            let header = crate::view::header_rect(v, c.text_width(&crate::view::header_text(&g), 1));
            assert!(within(v, header), "header {header:?} in {v:?}");
            for hint in ["Tab your things", "Z act   Tab your things", "Z act   Tab winter & pack   Day 1/2   Bell 20:00"] {
                let (_, r) = crate::view::hint_layout(&c, v, hint);
                assert!(within(v, r), "hint {r:?} in {v:?}");
            }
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
            let s = crate::winter_view::spot(v);
            assert!(within(v, (s.x, s.y + 25, s.w, 430)));
        }
    }

    /// The pixels of a box round the player's feet at (x, y) on the frame.
    fn around(frame: &platform::Frame, x: i32, y: i32) -> Vec<u8> {
        let w = platform::SCREEN_W as i32;
        (y - 48..y + 8).flat_map(|yy| (x - 24..x + 24).map(move |xx| (xx, yy))).map(|(xx, yy)| frame.pixels[(yy * w + xx) as usize]).collect()
    }

    #[test]
    fn the_player_stands_in_the_middle_of_the_world() {
        let mut g = noon();
        g.bubbles.clear();
        let t = g.tile;
        let whole = {
            let mut frame = platform::Frame::new();
            crate::view::game(&mut Canvas::new(&mut frame), &g);
            frame
        };
        for table in [LEFT, RIGHT] {
            g.screen = Screen::from_table(table).unwrap();
            let v = g.screen.world;
            let (cx, cy) = g.camera();
            assert_eq!((g.x - cx, g.y - cy), (v.x + v.w / 2, v.y + v.h / 2 + t / 4));
            let mut frame = platform::Frame::new();
            crate::view::game(&mut Canvas::new(&mut frame), &g);
            let (ox, oy) = (platform::SCREEN_W as i32 / 2, platform::SCREEN_H as i32 / 2 + t / 4);
            assert!(around(&frame, v.x + v.w / 2, v.y + v.h / 2 + t / 4) == around(&whole, ox, oy), "the player is drawn where the whole screen drew them, moved to the world's middle");
        }
    }

    #[test]
    fn a_click_at_a_persons_feet_finds_them_in_a_narrow_world() {
        let mut g = noon();
        g.screen = Screen::from_table(RIGHT).unwrap();
        let v = g.screen.world;
        let mut found = 0;
        for who in outdoors(&g) {
            let (fx, fy) = g.feet(who);
            (g.x, g.y) = (fx + g.tile, fy + 2 * g.tile);
            let (cx, cy) = g.camera();
            let (sx, sy) = (fx - cx, fy - cy - g.tile / 2);
            assert!(v.contains(sx, sy));
            let (wx, wy) = g.to_world(sx, sy).expect("inside the world");
            if g.hit(wx, wy) == Goal::Person(who) {
                found += 1;
            }
            assert_eq!(g.to_world(v.x - 1, sy), None);
            assert_eq!(g.to_world(v.x + v.w, sy), None);
        }
        // Two people may stand on one spot; most are found.
        assert!(found * 4 >= outdoors(&g).len() * 3, "{found}");
    }

    #[test]
    fn hearing_goes_by_tiles_not_by_where_the_world_is_drawn() {
        let mut g = noon();
        g.observing = true;
        let out = outdoors(&g);
        let (a, b) = (out[0], out[1]);
        let claim = Frame::new(Verb::Flee).agent(Ref::Someone);
        let talk = Talk { speaker: a, other: b, claim, sentence: String::new(), born: 0, until: 1, began: g.sim.now(), mark: 0, event: None, caught: Band::Out };
        let at = g.tile_of(a);
        let mut bands = Vec::new();
        for d in [0, 2, 4, 6, 9, 12, 16, 24] {
            (g.x, g.y) = ((at.x + d) * g.tile + g.tile / 2, at.y * g.tile + g.tile * 3 / 4);
            g.screen = Screen::whole();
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
        (g.x, g.y) = (fx + g.tile, fy + 2 * g.tile);
        g.toast = Some(("A toast that is long enough to wrap inside the world and not past it.".to_string(), u64::MAX));
        g.bubbles.push(crate::game::Bubble { who, text: "A bubble near the edge of the world, kept inside it.".to_string(), until: u64::MAX });
        let mut frame = platform::Frame::new();
        present::palette::apply(&present::palette::PALETTES[0], &mut frame);
        let mut c = Canvas::new(&mut frame);
        crate::view::game(&mut c, &g);
        let s = g.screen.side;
        c.fill(s.x, s.y, s.w, s.h, present::palette::SHADE);
        std::fs::create_dir_all("D:/Temp/view-pkt-shots").unwrap();
        std::fs::write("D:/Temp/view-pkt-shots/world-60.bmp", crate::shot::bmp(&frame)).unwrap();
    }
}
