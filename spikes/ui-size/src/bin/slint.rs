//! Slint's software renderer with a minimal platform: one window of text and a list into an
//! RGB565 buffer, with no windowing system.
#[path = "../out.rs"]
mod out;
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType, Rgb565Pixel};
use std::rc::Rc;
slint::slint! {
    export component Book inherits Window {
        width: 640px; height: 480px;
        in property <string> heading: "Your book";
        Rectangle { x: 40px; y: 40px; width: 400px; height: 300px; border-radius: 6px; background: #f0e8d0; border-width: 2px; border-color: #604028;
            Text { x: 10px; y: 6px; text: root.heading; color: #181418; }
            VerticalLayout { y: 30px; height: 200px; padding: 10px;
                Text { text: "1 x loaf of bread"; }
                Text { text: "2 x hide"; }
            }
        }
    }
}
struct Plat(Rc<MinimalSoftwareWindow>);
impl slint::platform::Platform for Plat {
    fn create_window_adapter(&self) -> Result<Rc<dyn slint::platform::WindowAdapter>, slint::PlatformError> {
        Ok(self.0.clone())
    }
}
fn main() {
    let w = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(Plat(w.clone()))).unwrap();
    let ui = Book::new().unwrap();
    ui.set_heading(format!("Your book {}", out::arg_n()).into());
    w.set_size(slint::PhysicalSize::new(640, 480));
    let mut buf = vec![Rgb565Pixel(0); 640 * 480];
    w.draw_if_needed(|r| {
        r.render(&mut buf, 640);
    });
    let px: Vec<u8> = buf.iter().map(|p| (p.0 >> 8) as u8).collect();
    out::save(&px);
}
