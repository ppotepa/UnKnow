//! Route C: a window with tabs, a list and a tooltip, drawn by `pane` on present's canvas.
#[path = "../out.rs"]
mod out;
use pane::*;
fn main() {
    let mut fr = platform::Frame::new();
    let theme = Theme::generate(out::arg_n() as u64, &present::palette::PALETTES[0].colors);
    let font = Font::proportional();
    let mut desk = Desk::default();
    desk.open(1, Rect::new(40, 40, 400, 300));
    let input = Input { pointer: Pointer { x: 100, y: 120, ..Default::default() }, nav: vec![Nav::Down] };
    let mut c = present::Canvas::new(&mut fr);
    let mut p = Painter::new(&mut c);
    desk.begin(&input, p.bounds());
    let (mut ui, _) = desk.ui(1, &mut p, &theme, &font, &input, "Your book");
    let mut a = ui.area;
    let mut sel = 0;
    ui.tabs(a.take_top(18), &["Things", "Self", "People"], &mut sel);
    let mut st = ListState::default();
    let rows = ["one row", "another row", "a third"];
    ui.list(a, &mut st, &[18; 3], &mut |ui, i, r, look| {
        ui.font.draw(ui.p, r.x + 4, r.y + 4, rows[i], look.ink, 1, false);
    });
    ui.tooltip("a tip");
    let tips = std::mem::take(&mut ui.tips);
    draw_tips(&mut p, &theme, &font, &tips);
    out::save(&fr.pixels);
}
