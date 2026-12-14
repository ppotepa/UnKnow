//! embedded-graphics drawing straight into palette indexes: a rounded window, a title and text.
#[path = "../out.rs"]
mod out;
use embedded_graphics::{mono_font::{ascii::FONT_6X10, MonoTextStyle}, pixelcolor::Gray8, prelude::*, primitives::{PrimitiveStyle, Rectangle, RoundedRectangle}, text::Text};
struct Frame(Vec<u8>);
impl OriginDimensions for Frame {
    fn size(&self) -> Size {
        Size::new(640, 480)
    }
}
impl DrawTarget for Frame {
    type Color = Gray8;
    type Error = core::convert::Infallible;
    fn draw_iter<I: IntoIterator<Item = Pixel<Gray8>>>(&mut self, it: I) -> Result<(), Self::Error> {
        for Pixel(p, c) in it {
            if p.x >= 0 && p.y >= 0 && p.x < 640 && p.y < 480 {
                self.0[p.y as usize * 640 + p.x as usize] = c.luma();
            }
        }
        Ok(())
    }
}
fn main() {
    let mut f = Frame(vec![5; 640 * 480]);
    let r = out::arg_n() as u32 + 4;
    RoundedRectangle::with_equal_corners(Rectangle::new(Point::new(40, 40), Size::new(400, 300)), Size::new(r, r)).into_styled(PrimitiveStyle::with_fill(Gray8::new(2))).draw(&mut f).ok();
    Text::new("Your book", Point::new(50, 56), MonoTextStyle::new(&FONT_6X10, Gray8::new(1))).draw(&mut f).ok();
    out::save(&f.0);
}
