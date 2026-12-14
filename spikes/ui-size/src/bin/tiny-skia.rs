//! 2D only: a rounded, anti-aliased window with a gradient title bar into an RGBA pixmap.
#[path = "../out.rs"]
mod out;
use tiny_skia::*;
fn main() {
    let mut pm = Pixmap::new(640, 480).unwrap();
    let r = 6.0 + out::arg_n() as f32;
    let mut pb = PathBuilder::new();
    pb.move_to(40.0 + r, 40.0);
    pb.line_to(440.0 - r, 40.0);
    pb.quad_to(440.0, 40.0, 440.0, 40.0 + r);
    pb.line_to(440.0, 340.0);
    pb.line_to(40.0, 340.0);
    pb.line_to(40.0, 40.0 + r);
    pb.quad_to(40.0, 40.0, 40.0 + r, 40.0);
    pb.close();
    let path = pb.finish().unwrap();
    let mut p = Paint::default();
    p.shader = LinearGradient::new(Point::from_xy(0.0, 40.0), Point::from_xy(0.0, 340.0), vec![GradientStop::new(0.0, Color::from_rgba8(240, 232, 208, 255)), GradientStop::new(1.0, Color::from_rgba8(96, 64, 40, 255))], SpreadMode::Pad, Transform::identity()).unwrap();
    p.anti_alias = true;
    pm.fill_path(&path, &p, FillRule::Winding, Transform::identity(), None);
    let px: Vec<u8> = pm.data().chunks(4).map(|c| c[0] / 4).collect();
    out::save(&px);
}
