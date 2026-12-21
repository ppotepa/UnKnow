use super::*;

/// Every icon the library draws: the plain ones, the twelve items and the professions.
fn every_icon() -> Vec<IconId> {
    use IconId::*;
    let mut all = vec![GoldCoin, Job, Trade, Request, Rumour, Inventory, Location, Reputation, Time, Warning, Unknown, Notice, Talk, Inspect, Heart, Lock, Check];
    all.extend((0..12).map(Item));
    all.extend((0..PROFESSIONS.len() as u8).map(Profession));
    all
}

/// The set pixels of a layer as rows of text, for comparing and for reading a failure.
fn picture(rows: &[u8], size: u8) -> Vec<String> {
    (0..size as usize).map(|y| (0..size as usize).map(|x| if lit(rows, size, x, y) { '#' } else { '.' }).collect()).collect()
}

#[test]
fn every_icon_has_art_at_each_size() {
    for id in every_icon() {
        for size in [8u8, 12] {
            let g = glyph(id, size);
            let bytes = (if size > 8 { 2 } else { 1 }) * size as usize;
            assert_eq!(g.size, size, "{id:?} has no {size} px art");
            assert_eq!(g.rim.len(), bytes, "{id:?} {size} px rim has the wrong number of rows");
            assert!(g.fill.is_empty() || g.fill.len() == bytes, "{id:?} {size} px fill has the wrong number of rows");
            assert!(picture(g.rim, size).iter().any(|r| r.contains('#')), "{id:?} {size} px rim is empty");
        }
    }
    let coin = glyph(IconId::GoldCoin, 16);
    assert_eq!((coin.size, coin.rim.len(), coin.fill.len()), (16, 32, 32));
}

#[test]
fn rim_and_fill_layers_do_not_overlap_cells_that_must_stay_clear() {
    for size in [8u8, 12, 16] {
        let g = glyph(IconId::GoldCoin, size);
        assert_eq!(g.size, size);
        let mut shine = 0;
        for y in 0..size as usize {
            for x in 0..size as usize {
                let (rim, fill) = (lit(g.rim, size, x, y), lit(g.fill, size, x, y));
                assert!(!(rim && fill), "coin {size} px: rim and fill both set at ({x}, {y})");
                shine += (!rim && !fill && x > 0 && x + 1 < size as usize && y > 0 && y + 1 < size as usize && lit(g.fill, size, x + 1, y)) as i32;
            }
        }
        assert!(shine > 0, "coin {size} px has no gap between the layers for the shine");
    }
}

#[test]
fn all_twelve_items_have_distinct_glyphs() {
    for size in [8u8, 12] {
        let pics: Vec<Vec<String>> = (0..12).map(|i| picture(glyph(IconId::Item(i), size).rim, size)).collect();
        for a in 0..12 {
            for b in a + 1..12 {
                assert_ne!(pics[a], pics[b], "items {a} and {b} share a {size} px silhouette");
            }
        }
    }
}

#[test]
fn size_snaps_to_the_nearest_supported() {
    assert_eq!(glyph(IconId::Job, 0).size, 8);
    assert_eq!(glyph(IconId::Job, 9).size, 8);
    assert_eq!(glyph(IconId::Job, 10).size, 8);
    assert_eq!(glyph(IconId::Job, 11).size, 12);
    assert_eq!(glyph(IconId::Job, 14).size, 12);
    // The job icon has no 16 px art, so the 12 px one answers.
    assert_eq!(glyph(IconId::Job, 16).size, 12);
    assert_eq!(glyph(IconId::GoldCoin, 15).size, 16);
    assert_eq!(glyph(IconId::GoldCoin, 255).size, 16);
}

#[test]
fn draw_money_width_grows_with_digits() {
    let font = Font::proportional();
    let mut buffer = Buffer::new(120, 12);
    let mut p = Painter::new(&mut buffer);
    let w1 = draw_money(&mut p, &font, 0, 0, 5, 1);
    let w2 = draw_money(&mut p, &font, 0, 0, 50, 1);
    let w3 = draw_money(&mut p, &font, 0, 0, 500, 1);
    assert!(w1 > 10, "the coin and a gap come before the number: {w1}");
    assert!(w1 < w2 && w2 < w3, "{w1} {w2} {w3}");
    assert_eq!(w2 - w1, font.measure_as("0", Role::Body));
    assert!(buffer.px.iter().any(|&c| c == pal_crop()), "the coin body is drawn in the crop colour");
}

fn pal_crop() -> u8 {
    present::palette::CROP
}

#[test]
fn unknown_profession_falls_back() {
    assert_eq!(profession_id("smith"), IconId::Profession(0));
    assert_eq!(profession_id("poet"), IconId::Unknown);
    for size in [8u8, 12] {
        assert_eq!(glyph(IconId::Profession(200), size), glyph(IconId::Unknown, size));
        assert_eq!(glyph(IconId::Item(200), size), glyph(IconId::Unknown, size));
    }
    assert_ne!(glyph(IconId::Profession(0), 8), glyph(IconId::Unknown, 8), "a known trade has its own art");
}
