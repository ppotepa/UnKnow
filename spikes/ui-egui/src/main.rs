//! Route A prototype: the book, a shop and the notice board in egui, rasterised by
//! egui_software_backend into RGBA over the live world, then fitted to the 64-colour
//! palette. Writes the indexed picture to --shot and the RGBA one beside it (.rgb.bmp).
#![allow(deprecated)]

#[path = "../../ui-common/common.rs"]
mod common;

use common::{faces, text, Step};
use egui::{Color32, Pos2, Rect, Vec2};
use egui_software_backend::{BufferMutRef, ColorFieldOrder, EguiSoftwareRender};

const W: usize = 640;
const H: usize = 480;

fn c32(pal: &[platform::Rgb; 64], i: u8) -> Color32 {
    let c = pal[i as usize];
    Color32::from_rgb(c.r, c.g, c.b)
}

/// The game's sprite of a person as an egui image.
fn sprite(pal: &[platform::Rgb; 64], f: &present::sprite::Figure, unit: i32) -> egui::ColorImage {
    let mut fr = platform::Frame::new();
    fr.pixels.fill(255);
    present::sprite::person(&mut present::Canvas::new(&mut fr), 200, 300, unit, f);
    let (x0, y0, w, h) = (200 - 5 * unit, 300 - 22 * unit, 10 * unit, 22 * unit);
    let mut px = Vec::new();
    for y in y0..y0 + h {
        for x in x0..x0 + w {
            let i = fr.pixels[y as usize * 640 + x as usize];
            px.push(if i == 255 { Color32::from_rgb(104, 160, 72) } else { c32(pal, i) });
        }
    }
    egui::ColorImage { size: [w as usize, h as usize], pixels: px, source_size: Vec2::new(w as f32, h as f32) }
}

/// A look made from the palette: paper, ink, frame and accent as the game names them.
fn style(ctx: &egui::Context, pal: &[platform::Rgb; 64]) {
    use present::palette as p;
    let mut v = egui::Visuals::light();
    v.panel_fill = c32(pal, p::PAPER);
    v.window_fill = c32(pal, p::PAPER);
    v.extreme_bg_color = c32(pal, p::WALL);
    v.faint_bg_color = c32(pal, p::PATH);
    v.window_stroke = egui::Stroke::new(2.0_f32, c32(pal, p::TRUNK));
    v.override_text_color = Some(c32(pal, p::INK));
    v.selection.bg_fill = c32(pal, p::ACCENT);
    v.selection.stroke = egui::Stroke::new(1.0_f32, c32(pal, p::PAPER));
    v.widgets.hovered.weak_bg_fill = c32(pal, p::ROOF_LIGHT);
    v.widgets.inactive.weak_bg_fill = c32(pal, p::WALL);
    v.window_corner_radius = egui::CornerRadius::same(4);
    v.window_shadow = egui::Shadow { offset: [4, 4], blur: 6, spread: 0, color: Color32::from_black_alpha(90) };
    ctx.set_visuals(v);
}

struct App {
    tab: usize,
    cursor: usize,
    btab: usize,
    tex: Vec<egui::TextureHandle>,
}

fn book(ctx: &egui::Context, app: &mut App) {
    egui::Window::new("Your book").default_rect(Rect::from_min_size(Pos2::new(30.0, 45.0), Vec2::new(570.0, 380.0))).collapsible(false).resizable(false).show(ctx, |ui| {
        ui.horizontal(|ui| {
            for (i, t) in text::BOOK_TABS.iter().enumerate() {
                if ui.selectable_label(app.tab == i, *t).clicked() {
                    app.tab = i;
                }
            }
        });
        ui.separator();
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(150.0);
                ui.image((app.tex[0].id(), Vec2::new(100.0, 220.0) * 0.55));
                for (n, v) in text::METERS {
                    ui.horizontal(|ui| {
                        ui.label(n);
                        ui.add(egui::ProgressBar::new(v as f32 / 100.0).desired_width(70.0));
                    });
                }
                egui::Grid::new("skills").show(ui, |ui| {
                    for pair in text::SKILLS.chunks(2) {
                        for (n, v) in pair {
                            ui.label(*n);
                            ui.label(v.to_string());
                        }
                        ui.end_row();
                    }
                });
            });
            ui.vertical(|ui| {
                ui.heading(text::COINS);
                ui.label(format!("{}    {}", text::IN_HAND, text::WORN));
                egui::ScrollArea::vertical().max_height(200.0).show(ui, |ui| {
                    for (i, t) in text::THINGS.iter().enumerate() {
                        let r = ui.selectable_label(app.cursor == i, *t).on_hover_text(text::THING_USE[i]);
                        if r.clicked() {
                            app.cursor = i;
                        }
                    }
                });
                ui.separator();
                ui.label(text::THING_USE[app.cursor.min(1)]);
            });
        });
        ui.separator();
        ui.weak(text::BOOK_KEYS);
    });
}

fn shop(ctx: &egui::Context, app: &mut App) {
    egui::Window::new("Sarner Goods").default_rect(Rect::from_min_size(Pos2::new(85.0, 90.0), Vec2::new(470.0, 300.0))).collapsible(false).resizable(false).show(ctx, |ui| {
        ui.horizontal_top(|ui| {
            ui.image((app.tex[1].id(), Vec2::new(80.0, 176.0) * 0.6));
            ui.vertical(|ui| {
                ui.heading(text::KEEPER);
                ui.weak(format!("{}    {}", text::KEEPER_ABOUT, text::EXCHANGE));
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.label(egui::RichText::new(text::KEEPER_LINE).size(20.0));
                });
            });
        });
        ui.label(text::SHOP_TITLE);
        egui::ScrollArea::vertical().max_height(90.0).show(ui, |ui| {
            for (i, t) in text::WARES.iter().enumerate() {
                let r = ui.selectable_label(app.cursor == i, *t);
                if app.cursor == i {
                    r.scroll_to_me(None);
                }
            }
        });
        ui.weak(text::SHOP_KEYS);
    });
}

fn board(ctx: &egui::Context, app: &mut App) {
    egui::Window::new(text::BOARD).default_rect(Rect::from_min_size(Pos2::new(30.0, 70.0), Vec2::new(520.0, 330.0))).collapsible(false).resizable(false).show(ctx, |ui| {
        ui.horizontal(|ui| {
            for (i, t) in text::BOARD_TABS.iter().enumerate() {
                if ui.selectable_label(app.btab == i, *t).clicked() {
                    app.btab = i;
                }
            }
        });
        egui::ScrollArea::vertical().max_height(250.0).show(ui, |ui| {
            let rows: Vec<String> = match app.btab {
                0 => text::NEWS.iter().map(|s| s.to_string()).collect(),
                2 => vec![text::BOARD_REQUEST.to_string()],
                3 => text::GOODS.iter().map(|g| format!("{} {}", g.1, g.2)).collect(),
                _ => Vec::new(),
            };
            for (i, r) in rows.iter().enumerate() {
                let _ = ui.selectable_label(app.cursor == i, r);
            }
        });
        ui.weak(text::BOARD_KEYS);
    });
    egui::Window::new("Requests (1)").default_rect(Rect::from_min_size(Pos2::new(330.0, 220.0), Vec2::new(260.0, 70.0))).max_width(270.0).collapsible(false).resizable(false).show(ctx, |ui| {
        ui.horizontal_top(|ui| {
            ui.image((app.tex[2].id(), Vec2::new(20.0, 44.0)));
            ui.vertical(|ui| {
                ui.set_max_width(220.0);
                ui.add(egui::Label::new(text::BOARD_REQUEST).wrap());
            });
        });
    });
}

fn main() {
    let a = common::args();
    let pal = common::colors(a.palette);
    let ctx = egui::Context::default();
    style(&ctx, &pal);
    let world = common::world();
    let mut app = App { tab: 0, cursor: 0, btab: 0, tex: Vec::new() };
    app.tex.push(ctx.load_texture("player", sprite(&pal, &faces::player(), 5), egui::TextureOptions::NEAREST));
    app.tex.push(ctx.load_texture("keeper", sprite(&pal, &faces::keeper(), 4), egui::TextureOptions::NEAREST));
    app.tex.push(ctx.load_texture("alta", sprite(&pal, &faces::board(1), 2), egui::TextureOptions::NEAREST));
    let mut steps = common::parse_keys(&a.keys);
    // Idle frames at the end, so that a tooltip has its delay and the layout settles.
    for _ in 0..40 {
        steps.push(Step::Wheel(0));
    }
    let mut sw = EguiSoftwareRender::new(ColorFieldOrder::Rgba);
    let mut rgba = vec![[0u8; 4]; W * H];
    let mut pos = Pos2::new(-100.0, -100.0);
    let mut last_pos = pos;
    for (k, s) in steps.iter().enumerate() {
        let mut events = Vec::new();
        match *s {
            Step::Left => app.tab = app.tab.saturating_sub(1),
            Step::Right => app.tab = (app.tab + 1).min(4),
            Step::Up => app.cursor = app.cursor.saturating_sub(1),
            Step::Down => app.cursor = (app.cursor + 1).min(7),
            Step::Move(x, y) => pos = Pos2::new(x as f32, y as f32),
            Step::Click(x, y) => {
                pos = Pos2::new(x as f32, y as f32);
                events.push(egui::Event::PointerMoved(pos));
                events.push(egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: Default::default() });
                events.push(egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: Default::default() });
            }
            Step::Wheel(n) if n != 0 => events.push(egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Line, delta: Vec2::new(0.0, n as f32), modifiers: Default::default(), phase: egui::TouchPhase::Move }),
            _ => {}
        }
        if a.screen == "board" {
            app.btab = app.tab.min(3);
        }
        if pos != last_pos {
            events.insert(0, egui::Event::PointerMoved(pos));
            last_pos = pos;
        }
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(W as f32, H as f32))),
            time: Some(k as f64 / 60.0),
            predicted_dt: 1.0 / 60.0,
            events,
            ..Default::default()
        };
        let out = ctx.run(input, |ctx| match a.screen.as_str() {
            "shop" => shop(ctx, &mut app),
            "board" => board(ctx, &mut app),
            _ => book(ctx, &mut app),
        });
        let prims = ctx.tessellate(out.shapes, out.pixels_per_point);
        for (i, p) in rgba.iter_mut().enumerate() {
            let c = pal[world[i] as usize];
            *p = [c.r, c.g, c.b, 255];
        }
        let mut buf = BufferMutRef::new(&mut rgba, W, H);
        sw.render(&mut buf, &prims, &out.textures_delta, out.pixels_per_point);
    }
    let flat: Vec<u8> = rgba.iter().flatten().copied().collect();
    let idx: Vec<u8> = rgba.iter().map(|p| common::nearest(&pal, p[0], p[1], p[2])).collect();
    let colours: std::collections::BTreeSet<[u8; 3]> = rgba.iter().map(|p| [p[0], p[1], p[2]]).collect();
    common::write_bmp(&a.shot, W, H, &idx, &pal);
    common::write_rgb_bmp(&format!("{}.rgb.bmp", a.shot.trim_end_matches(".bmp")), W, H, &flat);
    println!("{} indexed {:016x} rgba {:016x} distinct-rgb {}", a.shot, common::fnv(&idx), common::fnv(&flat), colours.len());
}
