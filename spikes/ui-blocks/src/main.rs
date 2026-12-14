//! Route B prototype: layout by taffy (flexbox, f32), shapes by tiny-skia (anti-aliased
//! RGBA), fitted to the 64-colour palette, then text and portraits drawn as palette
//! indexes with the project's own font. `--screen book|shop|board --keys --shot`.

#[path = "../../ui-common/common.rs"]
mod common;

use common::{faces, text, Step};
use pane::{Font, Painter, Rect};
use present::palette as pal;
use taffy::prelude::*;
use tiny_skia::{Color, FillRule, GradientStop, LinearGradient, Paint, PathBuilder, Pixmap, Point, SpreadMode, Transform};

/// A flexbox tree whose nodes are named, and their absolute rectangles after layout.
struct Lay {
    t: TaffyTree<()>,
    names: Vec<(&'static str, NodeId)>,
}

impl Lay {
    fn new() -> Lay {
        Lay { t: TaffyTree::new(), names: Vec::new() }
    }
    fn node(&mut self, name: &'static str, s: Style, kids: &[NodeId]) -> NodeId {
        let n = self.t.new_with_children(s, kids).unwrap();
        self.names.push((name, n));
        n
    }
    fn solve(&mut self, root: NodeId, w: usize, h: usize) -> Vec<(&'static str, Rect)> {
        self.t.compute_layout(root, Size { width: AvailableSpace::Definite(w as f32), height: AvailableSpace::Definite(h as f32) }).unwrap();
        let mut out = Vec::new();
        self.walk(root, 0.0, 0.0, &mut out);
        out
    }
    fn walk(&self, n: NodeId, ox: f32, oy: f32, out: &mut Vec<(&'static str, Rect)>) {
        let l = self.t.layout(n).unwrap();
        let (x, y) = (ox + l.location.x, oy + l.location.y);
        if let Some((name, _)) = self.names.iter().find(|(_, id)| *id == n) {
            out.push((name, Rect::new(x.round() as i32, y.round() as i32, l.size.width.round() as i32, l.size.height.round() as i32)));
        }
        for k in self.t.children(n).unwrap() {
            self.walk(k, x, y, out);
        }
    }
}

fn get(rs: &[(&str, Rect)], name: &str) -> Rect {
    rs.iter().find(|(n, _)| *n == name).map(|r| r.1).unwrap_or_default()
}

fn fixed_h(h: f32) -> Style {
    Style { size: Size { width: Dimension::auto(), height: Dimension::length(h) }, flex_shrink: 0.0, ..Default::default() }
}
fn fixed_w(w: f32, kids_column: bool) -> Style {
    Style {
        size: Size { width: Dimension::length(w), height: Dimension::auto() },
        flex_direction: if kids_column { FlexDirection::Column } else { FlexDirection::Row },
        gap: Size { width: LengthPercentage::length(4.0), height: LengthPercentage::length(4.0) },
        flex_shrink: 0.0,
        ..Default::default()
    }
}
fn grow(column: bool, gap: f32) -> Style {
    Style {
        flex_grow: 1.0,
        flex_basis: Dimension::length(0.0),
        flex_direction: if column { FlexDirection::Column } else { FlexDirection::Row },
        gap: Size { width: LengthPercentage::length(gap), height: LengthPercentage::length(gap) },
        ..Default::default()
    }
}
/// A window of at most w x h, centred in the frame, with a title bar and a footer.
fn window(l: &mut Lay, w: f32, h: f32, body: &[NodeId], frame: (usize, usize), dx: f32, dy: f32) -> NodeId {
    let title = l.node("title", fixed_h(16.0), &[]);
    let foot = l.node("foot", fixed_h(14.0), &[]);
    let mut kids = vec![title];
    kids.extend_from_slice(body);
    kids.push(foot);
    let win = l.node(
        "win",
        Style {
            size: Size { width: Dimension::length(w), height: Dimension::length(h) },
            max_size: Size { width: LengthPercentageAuto::percent(0.94), height: LengthPercentageAuto::percent(0.92) },
            flex_direction: FlexDirection::Column,
            padding: taffy::Rect { left: LengthPercentage::length(6.0), right: LengthPercentage::length(6.0), top: LengthPercentage::length(3.0), bottom: LengthPercentage::length(4.0) },
            gap: Size { width: LengthPercentage::length(4.0), height: LengthPercentage::length(5.0) },
            inset: taffy::Rect { left: LengthPercentageAuto::length(dx), right: LengthPercentageAuto::auto(), top: LengthPercentageAuto::length(dy), bottom: LengthPercentageAuto::auto() },
            position: Position::Relative,
            ..Default::default()
        },
        &kids,
    );
    l.node(
        "root",
        Style {
            size: Size { width: Dimension::length(frame.0 as f32), height: Dimension::length(frame.1 as f32) },
            justify_content: JustifyContent::CENTER,
            align_items: AlignItems::CENTER,
            ..Default::default()
        },
        &[win],
    )
}

fn rgba(p: &[platform::Rgb; 64], i: u8, a: u8) -> Color {
    let c = p[i as usize];
    Color::from_rgba8(c.r, c.g, c.b, a)
}

fn rounded(r: Rect, rad: f32) -> tiny_skia::Path {
    let (x, y, w, h) = (r.x as f32, r.y as f32, r.w as f32, r.h as f32);
    let mut pb = PathBuilder::new();
    pb.move_to(x + rad, y);
    pb.line_to(x + w - rad, y);
    pb.quad_to(x + w, y, x + w, y + rad);
    pb.line_to(x + w, y + h - rad);
    pb.quad_to(x + w, y + h, x + w - rad, y + h);
    pb.line_to(x + rad, y + h);
    pb.quad_to(x, y + h, x, y + h - rad);
    pb.line_to(x, y + rad);
    pb.quad_to(x, y, x + rad, y);
    pb.close();
    pb.finish().unwrap()
}

/// The shapes pass: anti-aliased RGBA.
struct Sk<'a> {
    px: Pixmap,
    pal: &'a [platform::Rgb; 64],
}

impl Sk<'_> {
    fn round(&mut self, r: Rect, rad: f32, c: u8, a: u8) {
        if r.w <= 0 || r.h <= 0 {
            return;
        }
        let mut p = Paint::default();
        p.set_color(rgba(self.pal, c, a));
        p.anti_alias = true;
        self.px.fill_path(&rounded(r, rad), &p, FillRule::Winding, Transform::identity(), None);
    }
    fn gradient(&mut self, r: Rect, rad: f32, top: u8, bottom: u8) {
        let mut p = Paint::default();
        p.shader = LinearGradient::new(
            Point::from_xy(0.0, r.y as f32),
            Point::from_xy(0.0, (r.y + r.h) as f32),
            vec![GradientStop::new(0.0, rgba(self.pal, top, 255)), GradientStop::new(1.0, rgba(self.pal, bottom, 255))],
            SpreadMode::Pad,
            Transform::identity(),
        )
        .unwrap();
        p.anti_alias = true;
        self.px.fill_path(&rounded(r, rad), &p, FillRule::Winding, Transform::identity(), None);
    }
    /// A window: a soft shadow by alpha, a frame, paper, a title bar with a gradient.
    fn window(&mut self, win: Rect, title: Rect, focused: bool) {
        for k in 1..=4 {
            self.round(Rect::new(win.x + 2 + k, win.y + 2 + k, win.w, win.h), 8.0, pal::INK, 28);
        }
        self.round(win, 7.0, pal::TRUNK, 255);
        self.round(Rect::new(win.x + 2, win.y + 2, win.w - 4, win.h - 4), 5.0, pal::PAPER, 255);
        let bar = Rect::new(win.x + 2, win.y + 2, win.w - 4, title.h + 2);
        if focused {
            self.gradient(bar, 5.0, pal::ROOF_LIGHT, pal::TRUNK);
        } else {
            self.round(bar, 5.0, pal::WALL, 255);
        }
    }
}

struct App {
    tab: usize,
    cursor: usize,
    scroll: i32,
    pointer: (i32, i32),
    clicked: Option<(i32, i32)>,
}

const ROW: i32 = 18;

fn main() {
    let a = common::args();
    let colors = common::colors(a.palette);
    let font = Font::proportional();
    let world = common::world();
    let (fw, fh) = (a.w, a.h);
    let mut app = App { tab: 0, cursor: 0, scroll: 0, pointer: (-100, -100), clicked: None };
    let mut steps = common::parse_keys(&a.keys);
    steps.push(Step::Wheel(0));
    let mut out = Vec::new();
    let mut rgba_out = Vec::new();
    for s in steps {
        app.clicked = None;
        match s {
            Step::Left => app.tab = app.tab.saturating_sub(1),
            Step::Right => app.tab = (app.tab + 1).min(if a.screen == "board" { 3 } else { 4 }),
            Step::Up => app.cursor = app.cursor.saturating_sub(1),
            Step::Down => app.cursor = (app.cursor + 1).min(7),
            Step::Move(x, y) => app.pointer = (x, y),
            Step::Click(x, y) => {
                app.pointer = (x, y);
                app.clicked = Some((x, y));
            }
            Step::Wheel(n) => app.scroll -= n * ROW,
            _ => {}
        }
        // Layout.
        let mut l = Lay::new();
        let root = match a.screen.as_str() {
            "shop" => {
                let card = l.node("card", fixed_w(96.0, true), &[]);
                let info = l.node("info", grow(true, 4.0), &[]);
                let badge = l.node("badge", fixed_w(40.0, true), &[]);
                let top = l.node("top", Style { size: Size { width: Dimension::auto(), height: Dimension::length(118.0) }, gap: Size { width: LengthPercentage::length(10.0), height: LengthPercentage::length(0.0) }, flex_shrink: 0.0, ..Default::default() }, &[card, info, badge]);
                let head = l.node("head", fixed_h(12.0), &[]);
                let list = l.node("list", grow(true, 0.0), &[]);
                window(&mut l, 470.0, 300.0, &[top, head, list], (fw, fh), 0.0, 0.0)
            }
            "board" => {
                let tabs = l.node("tabs", fixed_h(18.0), &[]);
                let list = l.node("list", grow(true, 0.0), &[]);
                window(&mut l, 520.0, 360.0, &[tabs, list], (fw, fh), -30.0, 0.0)
            }
            _ => {
                let tabs = l.node("tabs", fixed_h(18.0), &[]);
                let card = l.node("card", fixed_h(124.0), &[]);
                let meters = l.node("meters", fixed_h(48.0), &[]);
                let skills = l.node("skills", fixed_h(36.0), &[]);
                let left = l.node("left", fixed_w(150.0, true), &[card, meters, skills]);
                let head = l.node("head", fixed_h(36.0), &[]);
                let list = l.node("list", grow(true, 0.0), &[]);
                let detail = l.node("detail", fixed_h(30.0), &[]);
                let right = l.node("right", grow(true, 6.0), &[head, list, detail]);
                let body = l.node("body", grow(false, 10.0), &[left, right]);
                window(&mut l, 580.0, 390.0, &[tabs, body], (fw, fh), 0.0, 0.0)
            }
        };
        let rs = l.solve(root, fw, fh);
        let win = get(&rs, "win");
        let title = get(&rs, "title");
        // Tabs and rows: their rectangles come from the same numbers that draw them.
        let labels: &[&str] = match a.screen.as_str() {
            "board" => &text::BOARD_TABS,
            "shop" => &[],
            _ => &text::BOOK_TABS,
        };
        let tabs_r = get(&rs, "tabs");
        let mut tab_rects = Vec::new();
        let mut x = tabs_r.x;
        for t in labels {
            let w = font.measure(t, 1) + 14;
            tab_rects.push(Rect::new(x, tabs_r.y, w, tabs_r.h));
            x += w + 3;
        }
        if let Some((cx, cy)) = app.clicked {
            if let Some(i) = tab_rects.iter().position(|r| r.contains(cx, cy)) {
                app.tab = i;
            }
        }
        let list_r = get(&rs, "list");
        let rows: Vec<String> = match (a.screen.as_str(), app.tab) {
            ("shop", _) => text::WARES.iter().map(|s| s.to_string()).collect(),
            ("board", 0) => text::NEWS.iter().map(|s| s.to_string()).collect(),
            ("board", 2) => vec![text::BOARD_REQUEST.to_string()],
            ("board", 3) => text::GOODS.iter().map(|g| format!("{} {}", g.1, g.2)).collect(),
            ("board", _) => Vec::new(),
            (_, 0) => text::THINGS.iter().map(|s| s.to_string()).collect(),
            (_, 1) => text::SELF.iter().map(|s| s.to_string()).collect(),
            (_, 4) => text::PEOPLE.iter().map(|p| p.join(" ")).collect(),
            _ => Vec::new(),
        };
        let inner = Rect::new(list_r.x + 3, list_r.y + 3, list_r.w - 12, list_r.h - 6);
        let wrapped: Vec<Vec<String>> = rows.iter().map(|r| font.wrap(r, inner.w - 12, 1)).collect();
        let hs: Vec<i32> = wrapped.iter().map(|w| (w.len() as i32 * 10 + 8).max(ROW)).collect();
        let total: i32 = hs.iter().sum();
        let cur = app.cursor.min(rows.len().saturating_sub(1));
        let ctop: i32 = hs[..cur].iter().sum();
        if ctop < app.scroll {
            app.scroll = ctop;
        }
        if !hs.is_empty() && ctop + hs[cur] > app.scroll + inner.h {
            app.scroll = ctop + hs[cur] - inner.h;
        }
        app.scroll = app.scroll.clamp(0, (total - inner.h).max(0));

        // Shapes, in RGBA.
        let mut sk = Sk { px: Pixmap::new(fw as u32, fh as u32).unwrap(), pal: &colors };
        for (i, p) in sk.px.data_mut().chunks_mut(4).enumerate() {
            let (x, y) = (i % fw, i / fw);
            let c = colors[world[(y % 480) * 640 + x % 640] as usize];
            p.copy_from_slice(&[c.r, c.g, c.b, 255]);
        }
        sk.window(win, title, true);
        for (i, r) in tab_rects.iter().enumerate() {
            let on = i == app.tab;
            let hover = r.contains(app.pointer.0, app.pointer.1);
            sk.round(*r, 4.0, pal::TRUNK, 255);
            sk.round(Rect::new(r.x + 1, r.y + 1, r.w - 2, r.h - 2), 3.0, if on { pal::PAPER } else if hover { pal::ROOF_LIGHT } else { pal::WALL }, 255);
        }
        sk.round(list_r, 4.0, pal::WALL, 255);
        let mut y = inner.y - app.scroll;
        let mut hovered = None;
        for (i, h) in hs.iter().enumerate() {
            let r = Rect::new(inner.x, y, inner.w, *h).intersect(inner);
            if r.h > 0 {
                if i == cur {
                    sk.round(r, 3.0, pal::ACCENT, 255);
                } else if r.contains(app.pointer.0, app.pointer.1) {
                    sk.round(r, 3.0, pal::ACCENT, 70);
                }
                if r.contains(app.pointer.0, app.pointer.1) {
                    hovered = Some(i);
                }
            }
            y += h;
        }
        if total > inner.h {
            let track = Rect::new(list_r.x + list_r.w - 8, list_r.y + 3, 5, list_r.h - 6);
            sk.round(track, 2.5, pal::WALL_ALT, 255);
            let th = (track.h * inner.h / total).max(10);
            sk.round(Rect::new(track.x, track.y + (track.h - th) * app.scroll / (total - inner.h), 5, th), 2.5, pal::TRUNK, 255);
        }
        for name in ["card", "detail"] {
            let r = get(&rs, name);
            if r.w > 0 {
                sk.round(r, 4.0, pal::WALL, 255);
            }
        }
        let tip = if a.screen == "book" && app.tab == 0 { hovered.map(|i| text::THING_USE[i]) } else { None };
        let tip_r = Rect::new(app.pointer.0 + 12, app.pointer.1 + 14, font.measure(tip.unwrap_or(""), 1) + 12, 16);
        if tip.is_some() {
            sk.round(Rect::new(tip_r.x + 2, tip_r.y + 2, tip_r.w, tip_r.h), 4.0, pal::INK, 80);
            sk.round(tip_r, 4.0, pal::INK, 255);
            sk.round(tip_r.inset(1), 3.0, pal::PAPER, 255);
        }
        let note = Rect::new(win.x + win.w - 220, win.y + win.h / 2 - 10, 280, 96);
        if a.screen == "board" {
            sk.window(note, Rect::new(0, 0, 0, 16), true);
        }

        // Fit to the palette, then text and portraits as indexes.
        let rgba: Vec<u8> = sk.px.data().to_vec();
        let mut idx: Vec<u8> = rgba.chunks(4).map(|p| common::nearest(&colors, p[0], p[1], p[2])).collect();
        let mut buf = pane::Buffer { w: fw as i32, h: fh as i32, px: std::mem::take(&mut idx) };
        {
            let mut p = Painter::new(&mut buf);
            let title_s = match a.screen.as_str() {
                "shop" => "Sarner Goods",
                "board" => text::BOARD,
                _ => "Your book",
            };
            font.draw(&mut p, title.x + 4, title.y + 5, title_s, pal::PAPER, 1, true);
            for (r, t) in tab_rects.iter().zip(labels) {
                font.draw(&mut p, r.x + 7, r.y + 6, t, pal::INK, 1, false);
            }
            let old = p.set_clip(inner);
            let mut y = inner.y - app.scroll;
            for (i, w) in wrapped.iter().enumerate() {
                let ink = if i == cur { pal::PAPER } else { pal::INK };
                for (k, line) in w.iter().enumerate() {
                    font.draw(&mut p, inner.x + 6, y + 5 + k as i32 * 10, line, ink, 1, false);
                }
                y += hs[i];
            }
            p.set_clip(old);
            let foot = get(&rs, "foot");
            let keys = match a.screen.as_str() {
                "shop" => text::SHOP_KEYS,
                "board" => text::BOARD_KEYS,
                _ => text::BOOK_KEYS,
            };
            font.draw(&mut p, foot.x + 2, foot.y + 4, keys, pal::SHADE, 1, false);
            let sprite = |f: &present::sprite::Figure, unit: i32| {
                let mut fr = platform::Frame::new();
                fr.pixels.fill(255);
                present::sprite::person(&mut present::Canvas::new(&mut fr), 200, 300, unit, f);
                let mut v = Vec::new();
                for y in 300 - 22 * unit..300 {
                    v.extend_from_slice(&fr.pixels[y as usize * 640 + (200 - 5 * unit) as usize..y as usize * 640 + (200 + 5 * unit) as usize]);
                }
                (10 * unit, v)
            };
            match a.screen.as_str() {
                "shop" => {
                    let card = get(&rs, "card");
                    let (w, px) = sprite(&faces::keeper(), 4);
                    p.blit(card.x + (card.w - w) / 2, card.y + card.h - 92, w, &px, 255);
                    let info = get(&rs, "info");
                    font.draw(&mut p, info.x, info.y + 2, text::KEEPER, pal::INK, 2, false);
                    font.draw(&mut p, info.x, info.y + 22, &format!("{}   {}", text::KEEPER_ABOUT, text::EXCHANGE), pal::SHADE, 1, false);
                    font.draw(&mut p, info.x + 8, info.y + 52, text::KEEPER_LINE, pal::INK, 2, false);
                    let badge = get(&rs, "badge");
                    let (w, px) = sprite(&faces::player(), 2);
                    p.blit(badge.x + (badge.w - w) / 2, badge.y + 4, w, &px, 255);
                    font.draw(&mut p, get(&rs, "head").x, get(&rs, "head").y + 2, text::SHOP_TITLE, pal::INK, 1, false);
                }
                "board" => {
                    font.draw(&mut p, note.x + 6, note.y + 7, "Requests (1)", pal::PAPER, 1, true);
                    let (w, px) = sprite(&faces::board(1), 2);
                    p.blit(note.x + 8, note.y + 24, w, &px, 255);
                    for (k, line) in font.wrap(text::BOARD_REQUEST, 220, 1).iter().enumerate() {
                        font.draw(&mut p, note.x + 40, note.y + 26 + k as i32 * 10, line, pal::INK, 1, false);
                    }
                }
                _ => {
                    let card = get(&rs, "card");
                    let (w, px) = sprite(&faces::player(), 5);
                    p.blit(card.x + (card.w - w) / 2, card.y + 8, w, &px, 255);
                    let m = get(&rs, "meters");
                    for (k, (n, v)) in text::METERS.iter().enumerate() {
                        let y = m.y + k as i32 * 12;
                        font.draw(&mut p, m.x, y, n, pal::INK, 1, false);
                        p.fill(Rect::new(m.x + 62, y + 1, 86, 7), pal::SHADE);
                        p.fill(Rect::new(m.x + 63, y + 2, 84 * *v as i32 / 100, 5), pal::ACCENT);
                    }
                    let s = get(&rs, "skills");
                    for (k, (n, v)) in text::SKILLS.iter().enumerate() {
                        let (x, y) = (s.x + (k as i32 % 2) * 75, s.y + (k as i32 / 2) * 11);
                        font.draw(&mut p, x, y, &format!("{n} {v}"), pal::INK, 1, false);
                    }
                    let h = get(&rs, "head");
                    if app.tab == 0 {
                        font.draw(&mut p, h.x, h.y, text::COINS, pal::INK, 2, false);
                        font.draw(&mut p, h.x, h.y + 20, &format!("{}   {}", text::IN_HAND, text::WORN), pal::SHADE, 1, false);
                        let d = get(&rs, "detail");
                        font.draw(&mut p, d.x + 6, d.y + 11, text::THING_USE[cur.min(1)], pal::INK, 1, false);
                    }
                }
            }
            if let Some(t) = tip {
                font.draw(&mut p, tip_r.x + 6, tip_r.y + 4, t, pal::INK, 1, false);
            }
        }
        out = buf.px;
        rgba_out = rgba;
    }
    common::write_bmp(&a.shot, fw, fh, &out, &colors);
    common::write_rgb_bmp(&format!("{}.rgb.bmp", a.shot.trim_end_matches(".bmp")), fw, fh, &rgba_out);
    println!("{} {:016x}", a.shot, common::fnv(&out));
}
