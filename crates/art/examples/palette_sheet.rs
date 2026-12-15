//! Writes the palette sheet as a PNG: every colour of every palette, and every tile in colour and
//! in grey. Usage: palette_sheet <out.png>.

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| "palette-sheet.png".to_string());
    std::fs::write(&path, art::sheet::png()).expect("write the sheet");
    println!("wrote {path}");
}
