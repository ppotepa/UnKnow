//! Text layout and shaping: one paragraph wrapped and rasterised with a TTF file given as the
//! second argument (no system fonts loaded). The font file is not in the binary.
#[path = "../out.rs"]
mod out;
use cosmic_text::*;
fn main() {
    let path = std::env::args().nth(2).unwrap_or_default();
    let mut db = fontdb::Database::new();
    let _ = db.load_font_file(path);
    let mut fs = FontSystem::new_with_locale_and_db("en-US".into(), db);
    let mut cache = SwashCache::new();
    let mut buf = Buffer::new(&mut fs, Metrics::new(13.0, 16.0));
    buf.set_size(Some(200.0), Some(100.0));
    buf.set_text("Alta Garr wants someone to kill the boar. Reward: 28 coins.", &Attrs::new(), Shaping::Advanced, None);
    buf.shape_until_scroll(&mut fs, false);
    let mut px = vec![0u8; 640 * 480];
    buf.draw(&mut fs, &mut cache, Color::rgb(0, 0, 0), |x, y, _w, _h, c| {
        if (0..640).contains(&x) && (0..480).contains(&y) {
            px[y as usize * 640 + x as usize] = c.a();
        }
    });
    out::save(&px);
}
