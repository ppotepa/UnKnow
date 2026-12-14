//! Route A: one egui window with a label, a button and a list, rasterised in software.
#[path = "../out.rs"]
mod out;
fn main() {
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(640.0, 480.0))),
        ..Default::default()
    };
    #[allow(deprecated)]
    let o = ctx.run(input, |ctx| {
        egui::Window::new("Your book").show(ctx, |ui| {
            ui.label("40 coins");
            let _ = ui.button("Things");
            egui::ScrollArea::vertical().show(ui, |ui| {
                for i in 0..out::arg_n() + 3 {
                    let _ = ui.selectable_label(i == 0, format!("row {i}"));
                }
            });
        });
    });
    let prims = ctx.tessellate(o.shapes, o.pixels_per_point);
    let mut buf = vec![[0u8; 4]; 640 * 480];
    let mut sw = egui_software_backend::EguiSoftwareRender::new(egui_software_backend::ColorFieldOrder::Rgba);
    sw.render(&mut egui_software_backend::BufferMutRef::new(&mut buf, 640, 480), &prims, &o.textures_delta, o.pixels_per_point);
    let px: Vec<u8> = buf.iter().map(|p| p[0] / 4).collect();
    out::save(&px);
}
