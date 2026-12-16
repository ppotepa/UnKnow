//! The player's sound setting and its two buttons in the top-left corner of the world:
//! "music" and "sound" (the effects). The setting is the player's, not the world's: it is in
//! no hash, no save of the simulation and no chronicle.

use crate::game::Game;
use crate::screen::Layout;
use pane::{Font, FrameSurface, Painter, Rect, Role, Theme};

/// What the player lets be heard. Both on and the music at its full level by default;
/// `--music 0|1`, `--effects 0|1` and `--volume 0..100` set it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Audible {
    pub music: bool,
    pub effects: bool,
    /// The level of the music in percent of its usual level, 0 to 100. The effects keep theirs.
    pub volume: u8,
}

impl Default for Audible {
    fn default() -> Self {
        Audible { music: true, effects: true, volume: 100 }
    }
}

/// The setting asked for by `--music 0|1`, `--effects 0|1` and `--volume N` among the arguments.
pub(crate) fn audible_of(args: &[String]) -> Audible {
    let value = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).and_then(|v| v.parse::<u64>().ok());
    Audible {
        music: value("--music").is_none_or(|v| v != 0),
        effects: value("--effects").is_none_or(|v| v != 0),
        volume: value("--volume").map_or(100, |v| v.min(100) as u8),
    }
}

/// The two buttons' labels: music, then sound effects.
const LABELS: [&str; 2] = ["music", "sound"];

/// Gap from the world's edges and between the buttons, in pixels.
const GAP: i32 = 2;

/// Height of the one-line status bar of the `Full` layout (`side::draw_bar`).
const BAR: i32 = 14;

/// The rectangles of the music button and the sound button, side by side in the top-left
/// corner of the world, below the status bar when that is drawn. None while a window or the
/// register covers the world, or where the research panel lies over them.
pub(crate) fn audible_rects(g: &Game) -> Option<[Rect; 2]> {
    if crate::windows::kind(g).is_some() || g.winter_cursor().is_some() {
        return None;
    }
    let world = g.screen.world;
    let font = Font::proportional();
    let bar = if g.screen.layout == Layout::Full && g.screen.hidden { BAR } else { 0 };
    let h = font.line + 4;
    let y = world.y + GAP + bar;
    let mut x = world.x + GAP;
    let mut out = [Rect::new(0, 0, 0, 0); 2];
    for (r, label) in out.iter_mut().zip(LABELS) {
        let w = font.measure_as(label, Role::Body) + 8;
        *r = Rect::new(x, y, w, h);
        x += w + GAP;
    }
    let inside = out[1].x + out[1].w <= world.x + world.w && y + h <= world.y + world.h;
    let covered = g.research.is_some() && !g.screen.hidden && out.iter().any(|r| overlaps(*r, g.screen.side));
    (inside && !covered).then_some(out)
}

fn overlaps(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
}

/// A left click at a frame pixel: when it is on a button, flips that setting and says so.
pub(crate) fn click(g: &mut Game, x: i32, y: i32) -> bool {
    let Some(rects) = audible_rects(g) else { return false };
    if rects[0].contains(x, y) {
        g.audible.music = !g.audible.music;
        true
    } else if rects[1].contains(x, y) {
        g.audible.effects = !g.audible.effects;
        true
    } else {
        false
    }
}

/// Draws the two buttons over the world. On: the normal button (paper, frame, ink). Off: the
/// darker paper, faint text and a line through the word, so that it reads without colour.
pub(crate) fn draw(frame: &mut platform::Frame, g: &Game) {
    let Some(rects) = audible_rects(g) else { return };
    let colors: [platform::Rgb; 64] = std::array::from_fn(|i| frame.palette[i]);
    let theme = Theme::generate(g.sim.world().params.seed, &colors);
    let font = Font::proportional();
    let mut surface = FrameSurface::new(frame);
    let mut p = Painter::new(&mut surface);
    p.set_clip(g.screen.world);
    for ((r, label), on) in rects.iter().zip(LABELS).zip([g.audible.music, g.audible.effects]) {
        p.fill(*r, theme.frame);
        p.fill(r.inset(1), if on { theme.paper } else { theme.paper_dark });
        let (tx, ty) = (r.x + 4, r.y + 2);
        font.draw_as(&mut p, tx, ty, label, if on { theme.ink } else { theme.faint }, Role::Body);
        if !on {
            p.fill(Rect::new(tx - 1, ty + font.line / 2, font.measure_as(label, Role::Body) + 2, 1), theme.ink);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screen::Screen;
    use world::Params;

    fn at(w: i32, h: i32, layout: Layout, hidden: bool) -> Game {
        let mut g = Game::new(&Params { seed: 1, size: 44, people: 16, ..Params::default() }, 32);
        g.sim.advance(6 * 3600);
        g.screen = Screen::from_table_at(crate::screen::TABLE, w, h).unwrap().shaped(layout).viewed(hidden);
        g
    }

    const SIZES: [(i32, i32); 2] = [(960, 540), (640, 480)];
    const LAYOUTS: [(Layout, bool); 4] = [(Layout::Side, false), (Layout::Full, true), (Layout::Full, false), (Layout::Overlay, true)];

    #[test]
    fn the_rectangles_lie_in_the_world_and_clear_of_each_other_and_the_bar() {
        for (w, h) in SIZES {
            for (layout, hidden) in LAYOUTS {
                let g = at(w, h, layout, hidden);
                let [a, b] = audible_rects(&g).expect("buttons");
                let world = g.screen.world;
                for r in [a, b] {
                    assert!(r.x >= world.x && r.y >= world.y && r.x + r.w <= world.x + world.w && r.y + r.h <= world.y + world.h, "{w}x{h} {layout:?}: {r:?} outside {world:?}");
                }
                assert!(!overlaps(a, b), "{w}x{h} {layout:?}: buttons overlap");
                if layout == Layout::Full && hidden {
                    assert!(a.y >= world.y + BAR && b.y >= world.y + BAR, "{w}x{h}: buttons cover the bar");
                }
            }
        }
    }

    #[test]
    fn a_click_on_a_button_flips_only_its_setting_and_the_player_stays() {
        for (layout, hidden) in LAYOUTS {
            let mut g = at(960, 540, layout, hidden);
            let [a, b] = audible_rects(&g).unwrap();
            let (x, y) = (g.x, g.y);
            assert!(crate::side::click(&mut g, a.x + 2, a.y + 2));
            assert_eq!(g.audible, Audible { music: false, ..Audible::default() });
            assert!(crate::side::click(&mut g, b.x + b.w - 2, b.y + b.h - 2));
            assert_eq!(g.audible, Audible { music: false, effects: false, volume: 100 });
            assert!(crate::side::click(&mut g, a.x + 2, a.y + 2));
            assert_eq!(g.audible, Audible { effects: false, ..Audible::default() });
            assert_eq!((g.x, g.y), (x, y));
        }
    }

    #[test]
    fn a_click_beside_the_buttons_reaches_the_world() {
        let mut g = at(960, 540, Layout::Side, false);
        let [_, b] = audible_rects(&g).unwrap();
        assert!(!crate::side::click(&mut g, b.x + b.w + 1, b.y));
        assert!(!crate::side::click(&mut g, b.x, b.y + b.h + 1));
        assert_eq!(g.audible, Audible::default());
    }

    #[test]
    fn drawing_changes_pixels_only_inside_the_rectangles() {
        for (w, h) in SIZES {
            for (layout, hidden) in LAYOUTS {
                for off in [false, true] {
                    let mut g = at(w, h, layout, hidden);
                    g.audible = Audible { music: off, effects: off, volume: 100 };
                    let mut f = platform::Frame::new(w as usize, h as usize);
                    present::palette::apply(&present::palette::PALETTES[0], &mut f);
                    crate::view::frame(&mut f, &mut g);
                    let before = f.pixels.clone();
                    g.audible = Audible { music: !off, effects: !off, volume: 100 };
                    crate::view::frame(&mut f, &mut g);
                    let rects = audible_rects(&g).unwrap();
                    let mut changed = 0;
                    for (i, (a, b)) in before.iter().zip(&f.pixels).enumerate() {
                        let (px, py) = ((i % w as usize) as i32, (i / w as usize) as i32);
                        if a != b {
                            changed += 1;
                            assert!(rects.iter().any(|r| r.contains(px, py)), "{w}x{h} {layout:?}: pixel {px},{py} outside the buttons");
                        }
                    }
                    assert!(changed > 0, "{w}x{h} {layout:?}: nothing drawn");
                }
            }
        }
    }

    #[test]
    fn off_buttons_differ_from_on_buttons() {
        let mut g = at(960, 540, Layout::Side, false);
        let r = audible_rects(&g).unwrap()[0];
        let shot = |g: &Game| {
            let mut f = platform::Frame::new(960, 540);
            present::palette::apply(&present::palette::PALETTES[0], &mut f);
            draw(&mut f, g);
            (r.y..r.y + r.h).flat_map(|y| (r.x..r.x + r.w).map(move |x| (x, y))).map(|(x, y)| f.pixels[y as usize * 960 + x as usize]).collect::<Vec<_>>()
        };
        let on = shot(&g);
        g.audible.music = false;
        assert_ne!(on, shot(&g));
    }

    #[test]
    fn the_options_parse() {
        let a = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(audible_of(&a(&[])), Audible::default());
        assert_eq!(audible_of(&a(&["--music", "0", "--effects", "0"])), Audible { music: false, effects: false, volume: 100 });
        assert_eq!(audible_of(&a(&["--effects", "0"])), Audible { effects: false, ..Audible::default() });
        assert_eq!(audible_of(&a(&["--music", "1"])), Audible::default());
        assert_eq!(audible_of(&a(&["--volume", "40"])), Audible { volume: 40, ..Audible::default() });
        assert_eq!(audible_of(&a(&["--volume", "400"])).volume, 100);
    }
}
