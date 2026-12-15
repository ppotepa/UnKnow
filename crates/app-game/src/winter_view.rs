//! The square register and two still scenes share the same blue bowl.
use crate::game::Game;
use present::{canvas::Canvas, palette as p, ui};
use town::demo::Phase;
use world::items::Item;

/// The register's widest and its row step; rows start at `TOP` while it is open and at
/// `END_ROW` on the still scenes, from its origin.
const WIDTH: i32 = 536;
const ROW: i32 = 17;
const TOP: i32 = 209;
const END_ROW: i32 = 383;
/// The panel's top below the origin and its height; it is centred in the world.
pub(crate) const PANEL: (i32, i32) = (25, 430);

/// Where the register stands in the world: its left edge, its origin (the panel stands
/// `PANEL.0` below it) and its width.
#[derive(Clone, Copy)]
pub(crate) struct Spot {
    pub x: i32,
    pub y: i32,
    pub w: i32,
}

/// The register centred in the world `v`, as wide as it fits.
/// The area the register is centred in: the world, and the chat's dock under it, over which
/// the register is drawn again after the side (side/mod.rs) so that its tall panel fits the
/// smallest frame.
pub(crate) fn area(g: &Game) -> pane::Rect {
    let v = g.screen.world;
    pane::Rect::new(v.x, v.y, v.w, v.h + g.screen.dock.map_or(0, |d| d.h))
}

/// Where the key strip stands: at the foot of `area` while the register is open (its panel is
/// as tall as the smallest frame's world), else at the foot of the world.
pub(crate) fn strip_area(g: &Game) -> pane::Rect {
    if g.winter_cursor().is_some() && crate::windows::kind(g).is_none() { area(g) } else { g.screen.world }
}

pub(crate) fn spot(v: pane::Rect) -> Spot {
    let w = WIDTH.min(v.w - 8);
    let (top, h) = PANEL;
    Spot { x: v.x + (v.w - w) / 2, y: v.y + ((v.h - h) / 2 - top).max(0), w }
}

fn centered(c: &mut Canvas, s: Spot, y: i32, text: &str, color: u8, size: u32) {
    c.text(s.x + (s.w - c.text_width(text, size)) / 2, s.y + y, text, color, size);
}

fn paragraph(c: &mut Canvas, s: Spot, y: i32, text: &str, max: usize) {
    for (n, line) in ui::wrap(text, s.w - 48).iter().take(max).enumerate() {
        c.text(s.x + 24, s.y + y + 13 * n as i32, line, p::INK, 1);
    }
}

fn bowl(c: &mut Canvas, x: i32, y: i32, s: i32) {
    for (j, line) in [
        "#################", "#ooooooxoooooooo#", "#wwwwwwwowwwwwww#",
        " #WwwwwwwowwwwW# ", " #WwwwwwwwwwwwW# ", "  #WWwwwwwwwWW#  ",
        "   #WWWWWWWWW#   ", "    #########    ", "     #wwwww#     ",
        "     #######     ",
    ].iter().enumerate() {
        for (i, ch) in line.bytes().enumerate() {
            let ink = match ch { b'#' => p::INK, b'x' => p::INK, b'o' => p::PAPER, b'w' => p::WATER_ALT, b'W' => p::WATER, _ => continue };
            c.fill(x + i as i32 * s, y + j as i32 * s, s, s, ink);
        }
    }
}

pub(crate) fn row(g: &Game, x: i32, y: i32) -> Option<usize> {
    let w = g.winter.as_ref()?;
    let s = spot(area(g));
    let top = s.y + if w.clock.phase() == Phase::Open { TOP } else { END_ROW };
    if y < top || !(s.x + 16..s.x + s.w - 16).contains(&x) { return None; }
    let i = ((y - top) / ROW) as usize;
    (i < g.winter_rows().len()).then_some(i)
}

fn still_life(c: &mut Canvas, s: Spot, sheltered: bool, morning: bool) {
    let (x0, y0, w) = (s.x, s.y, s.w);
    c.fill(x0 + 14, y0 + 53, w - 28, 166, p::INK);
    let wood = if sheltered { p::TRUNK } else { p::ROCK_DARK };
    let sky = if morning { p::WATER_ALT } else { p::VOID };
    for i in 0..4 {
        let y = y0 + 172 + i * 11;
        c.fill(x0 + 14, y, w - 28, 10, wood);
        for j in 0..5 {
            c.fill(x0 + 22 + j * (w - 148) / 4 + i * 4, y + 3 + j % 3, 18 + j * 6, 1, p::INK);
        }
    }
    for i in 0..2 {
        let x = x0 + 67 + i * (w - 214);
        c.fill(x - 5, y0 + 76, 53, 78, wood);
        c.fill(x, y0 + 81, 43, 68, sky);
        for j in 0..9 {
            c.fill(x + 2 + j * 7 % 39, y0 + 84 + j * 13 % 61, 2, 2, p::PAPER);
        }
        c.fill(x + 20, y0 + 81, 3, 68, wood);
        c.fill(x, y0 + 110, 43, 3, wood);
        c.fill(x - 8, y0 + 151, 59, 4, p::ROCK_LIGHT);
    }
    if sheltered {
        c.fill(x0 + 154, y0 + 166, 12, 21, p::INK);
        c.fill(x0 + 156, y0 + 131, 8, 45, p::PAPER);
        c.fill(x0 + 159, y0 + 125, 2, 6, p::SHADE);
        c.fill(x0 + 157, y0 + 113, 6, 12, p::ACCENT);
        c.fill(x0 + 159, y0 + 108, 2, 13, p::PAPER);
        let right = x0 + w - 199;
        c.fill(right, y0 + 173, 46, 13, p::DOOR);
        c.fill(right + 4, y0 + 166, 38, 13, p::CROP);
        for n in 0..3 { c.fill(right + 10 + n * 11, y0 + 166, 3, 7, p::DIRT); }
    }
    c.fill(x0 + w / 2 - 57, y0 + 189, 112, 5, p::INK);
    bowl(c, x0 + w / 2 - 51, y0 + 132, 6);
}

pub(crate) fn draw(c: &mut Canvas, g: &Game) {
    let Some(w) = &g.winter else { return };
    let Some(cursor) = w.cursor else { return };
    let phase = w.clock.phase();
    let open = phase == Phase::Open;
    let rows = g.winter_rows();
    let s = spot(area(g));
    let (x0, y0) = (s.x, s.y);
    ui::panel(c, x0, y0 + PANEL.0, s.w, PANEL.1);
    let top = if open {
        c.fill(x0 + 5, y0 + 30, s.w - 10, 48, p::INK);
        bowl(c, x0 + 20, y0 + 43, 2);
        c.text(x0 + 66, y0 + 46, "ONE MORE BOWL", p::PAPER, 2);
        let Some([date, goal, line, story]) = register_text(g) else { return };
        c.text(x0 + s.w - 174, y0 + 50, &date, p::PAPER, 1);
        c.text(x0 + 24, y0 + 92, &goal, p::INK, 1);
        c.text(x0 + 24, y0 + 108, &line, p::INK, 1);
        c.fill(x0 + 22, y0 + 126, s.w - 44, 1, p::SHADE);
        paragraph(c, s, 140, &story, 4);
        c.fill(x0 + 22, y0 + 198, s.w - 44, 1, p::SHADE);
        TOP
    } else {
        let bed = w.beds.place().is_some();
        let morning = matches!(phase, Phase::Morning | Phase::Finished);
        still_life(c, s, bed, morning);
        let title = if phase == Phase::Finished { "THE END" } else if morning { "FIRST LIGHT" } else if bed { "A PLACE BY THE FIRE" } else { "THE PUBLIC BENCH" };
        centered(c, s, 238, title, p::INK, 2);
        if morning {
            let first = if bed { "You wake to the rattle of spoons. Your bowl is still on the shelf. You have a home for the winter." }
                else { "The keeper wakes you and pours hot broth. You have no winter place. The bench is already needed again." };
            paragraph(c, s, 278, first, 3);
            match w.reviewed {
                Some(true) => paragraph(c, s, 327, "Yesterday's reply is folded in your pocket. 'I'll go back.'", 2),
                Some(false) => paragraph(c, s, 327, "The worker's last reply still sounds uncertain.", 2),
                None => {}
            }
        } else {
            paragraph(c, s, 278, &w.dinner, 6);
        }
        END_ROW
    };
    let hover = if g.pointer.shown { row(g, g.pointer.x, g.pointer.y) } else { None };
    for (i, (_, label)) in rows.iter().enumerate() {
        let y = y0 + top + i as i32 * ROW;
        if i == cursor {
            c.fill(x0 + 16, y, s.w - 32, ROW - 1, p::INK);
            c.text(x0 + 24, y + 6, ">", p::ACCENT, 1);
        } else if hover == Some(i) {
            c.outline(x0 + 16, y, s.w - 32, ROW - 1, p::SHADE);
        }
        c.text(x0 + 40, y + 5, label, if i == cursor { p::PAPER } else { p::INK }, 1);
    }
    c.fill(x0 + 22, y0 + 418, s.w - 44, 1, p::SHADE);
    let foot = register_keys(g);
    let foot = if foot.is_empty() { "One More Bowl".to_string() } else { crate::hints::words(&foot) };
    centered(c, s, 432, &foot, p::INK, 1);
}

/// The keys of the register and its still scenes, as the phase has them, as (key, word):
/// the line under the rows and the key strip (`hints::strip_pairs`) both come from here.
/// None once the evening is finished.
pub(crate) fn register_keys(g: &Game) -> Vec<(&'static str, &'static str)> {
    match g.winter.as_ref().map(|w| w.clock.phase()) {
        // Once walking, Tab opens the register again (`hints::strip_pairs` says so then).
        Some(Phase::Open) => vec![("Arrows", "move"), ("E", "choose"), ("Esc", "walk")],
        Some(Phase::Finished) => Vec::new(),
        _ => vec![("E", "continue")],
    }
}

/// The register's words while it is open: the date, the goal, the pack and the story
/// of the moment, as the register shows them over its rows.
pub(crate) fn register_text(g: &Game) -> Option<[String; 4]> {
    let w = g.winter.as_ref()?;
    let now = g.sim.now();
    let date = format!("DAY {} / {}    {:02}:{:02}", w.clock.day(now), w.clock.span.days(), now.hour(), now.minute());
    let host = w.beds.route().and_then(|r| w.beds.host(r));
    let goal = match host {
        Some(h) if w.beds.pledged() => format!("Owed to {}    One loaf at the square before the bell", g.winter_name(h)),
        Some(h) => format!("Winter place secured with {}    Dinner at 20:00", g.winter_name(h)),
        None => format!("Find a warm bed before 20:00 on day {}.", w.clock.span.days()),
    };
    let pack = &g.soc.goods[g.player.index()];
    let line = format!("Your pack    Bread {}    Coins {}    Filing takes 5 min", pack.count(Item::Bread), g.life.coins(&g.soc, g.player));
    let story = if w.changing {
        "Switching returns the old payment. If the new arrangement falls through, your current terms still stand.".into()
    } else if let Some(a) = w.approaches.pending() {
        let label = g.known.short_label(g.sim.world(), a.who);
        format!("{label} stops beside you. 'Have you got a moment? There's something I wanted to tell you.'")
    } else if w.listening {
        w.reply.clone()
    } else if !g.at_register() {
        let at = g.player_tile();
        let x = w.square.x - at.x;
        let y = w.square.y - at.y;
        if g.room.is_some() { "Leave the building to return to the square.".into() }
        else { format!("Return to the square to file a claim. From here go {} {} and {} {}.", x.abs(), if x < 0 { "west" } else { "east" }, y.abs(), if y < 0 { "north" } else { "south" }) }
    } else if !w.reply.is_empty() {
        w.reply.clone()
    } else if let Some(case) = &w.case {
        format!("{} fears a thief took bread at {} and won't go back. {} insists the count was right.", g.winter_name_start(case.worker), g.sim.world().place(case.work).name, g.winter_name_start(case.witness))
    } else {
        "The cold has driven everyone downstairs. Sign here for a place or take your bowl to the public bench.".into()
    };
    Some([date, goal, line, story])
}
