//! The room as layers: each piece's picture covers its rectangles, fires and candles are where the art puts them,
//! and the floor with the layers draws what `room_with` draws.

use super::*;
use crate::view::sources::{Glow, GlowKind};
use kernel::PlaceId;
use present::palette::emissive;

fn room(w: i32, h: i32, things: &[(Furn, i32, i32)]) -> Room {
    Room { place: PlaceId(7), w, h, door: w / 2, things: things.iter().map(|&(f, x, y)| (f, Pos::new(x, y))).collect(), spots: Vec::new() }
}

fn tavern() -> Room {
    room(14, 10, &[(Furn::Counter, 1, 2), (Furn::Counter, 2, 2), (Furn::Counter, 3, 2), (Furn::Counter, 4, 2), (Furn::Hearth, 11, 1), (Furn::Barrel, 1, 1), (Furn::Barrel, 3, 1), (Furn::Table, 4, 4), (Furn::Table, 8, 4), (Furn::Table, 4, 7), (Furn::Table, 11, 7)])
}

fn home() -> Room {
    room(9, 7, &[(Furn::Bed, 1, 1), (Furn::Bed, 3, 1), (Furn::Hearth, 7, 1), (Furn::Table, 4, 4)])
}

fn store() -> Room {
    let mut things: Vec<(Furn, i32, i32)> = (1..9).map(|x| (Furn::Shelf, x, 1)).collect();
    things.extend((3..8).map(|x| (Furn::Counter, x, 3)));
    things.extend([(Furn::Barrel, 1, 4), (Furn::Barrel, 1, 5)]);
    room(11, 8, &things)
}

fn workshop() -> Room {
    let mut things: Vec<(Furn, i32, i32)> = (2..6).map(|x| (Furn::Bench, x, 1)).collect();
    things.extend([(Furn::Hearth, 9, 1), (Furn::Anvil, 7, 3), (Furn::Barrel, 1, 4)]);
    room(11, 8, &things)
}

fn shrine() -> Room {
    room(11, 9, &[(Furn::Altar, 5, 1), (Furn::Bench, 2, 4), (Furn::Bench, 3, 4), (Furn::Bench, 7, 4), (Furn::Bench, 8, 4)])
}

/// One piece of every kind in a row.
fn every() -> Room {
    let all = [Furn::Counter, Furn::Shelf, Furn::Table, Furn::Bench, Furn::Bed, Furn::Hearth, Furn::Barrel, Furn::Altar, Furn::Anvil];
    let things: Vec<(Furn, i32, i32)> = all.iter().enumerate().map(|(i, &f)| (f, 1 + i as i32, 2)).collect();
    room(11, 6, &things)
}

/// The colour a layer shows at the room pixel `(x, y)`, clear where it has no picture there.
fn at(l: &Layer, x: i32, y: i32) -> u8 {
    match &l.what {
        What::Sprite(cell, fx, fy) => cell.get(x - l.x + fx, y - l.base + fy),
        _ => art::CLEAR,
    }
}

fn cell_of(l: &Layer) -> &art::Cell {
    match &l.what {
        What::Sprite(cell, ..) => cell,
        _ => panic!("a room's layers are pictures"),
    }
}

#[test]
fn every_furniture_cell_covers_its_rectangles() {
    let empty = Things::default();
    let r = every();
    for t in [16, 24, 32, 48] {
        let strip = &layers(&r, t, None, 0, None, false)[0];
        assert_eq!((cell_of(strip).w, cell_of(strip).h), (r.w * t, t));
        assert_eq!(cell_of(strip).visible(), cell_of(strip).px.len(), "the back wall has no hole at {t}");
        for living in [None, Some(&empty)] {
            for fire in [None, Some(Fire::Hearth), Some(Fire::Embers)] {
                for candles in [false, true] {
                    let list = layers(&r, t, living, 5, fire, candles);
                    assert_eq!(list.len(), r.things.len() + 1);
                    for (l, &(f, p)) in list[1..].iter().zip(&r.things) {
                        let (rects, _) = piece(&r, (f, p), living, 5, fire, candles);
                        let (cell, (fx, fy)) = match &l.what {
                            What::Sprite(cell, fx, fy) => (cell, (*fx, *fy)),
                            _ => panic!("a piece is a picture"),
                        };
                        assert_eq!((l.base, l.rank, l.x), ((p.y + 1) * t, 1, p.x * t + t / 2), "{f:?} at {t}");
                        assert!(cell.w >= t && cell.h >= t && (0..cell.w).contains(&fx) && (1..=cell.h).contains(&fy), "{f:?}: the foot is inside the cell at {t}");
                        for rect in &rects {
                            let (a, b, c, d) = furniture::pixels(rect, t);
                            for y in b..d {
                                for x in a..c {
                                    assert_ne!(cell.get(x + fx - t / 2, y + fy - t), art::CLEAR, "{f:?} at {t}: the pixel ({x}, {y}) of {rect:?} is not drawn");
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The pixels of a cell in the fire's colours.
fn fire_pixels(l: &Layer) -> usize {
    cell_of(l).px.iter().filter(|&&p| emissive(p)).count()
}

#[test]
fn the_hearth_has_a_flame_only_when_it_burns() {
    let r = room(9, 7, &[(Furn::Hearth, 7, 1)]);
    let count = |fire, anim| fire_pixels(&layers(&r, 16, None, anim, fire, false)[1]);
    assert_eq!(count(None, 0), 0, "a cold hearth");
    assert_eq!(count(Some(Fire::Candle), 0), 0, "a candle is not the hearth's fire");
    let flame = count(Some(Fire::Hearth), 0);
    assert!(flame > 0, "a burning hearth shows its flame");
    assert_eq!(count(Some(Fire::Forge), 0), flame, "a forge shows the same flame");
    let embers = count(Some(Fire::Embers), 0);
    assert!(embers > 0 && embers < flame, "embers are a row of fire, less than a flame: {embers} against {flame}");
    let frames: Vec<Vec<u8>> = (0..4).map(|k| cell_of(&layers(&r, 16, None, k * 6, Some(Fire::Hearth), false)[1]).px.clone()).collect();
    assert!((1..4).all(|k| frames[k] != frames[0]), "each frame of the flame is its own picture");
    assert_eq!(frames[0], cell_of(&layers(&r, 16, None, 24, Some(Fire::Hearth), false)[1]).px, "the flame comes round after four frames");
    // Fire is the hearth's only: a table beside it is the same cold or burning.
    let both = room(9, 7, &[(Furn::Hearth, 7, 1), (Furn::Table, 4, 4)]);
    let table = |fire| cell_of(&layers(&both, 16, None, 0, fire, false)[2]).px.clone();
    assert_eq!(table(None), table(Some(Fire::Hearth)));
}

#[test]
fn candles_stand_on_every_tavern_table_when_lit() {
    let r = tavern();
    let tables: Vec<usize> = (0..r.things.len()).filter(|&i| r.things[i].0 == Furn::Table).collect();
    assert_eq!(tables.len(), 4);
    for t in [16, 32] {
        let lit = layers(&r, t, None, 0, None, true);
        let dark = layers(&r, t, None, 0, None, false);
        for &i in &tables {
            let (a, b) = (cell_of(&lit[i + 1]), cell_of(&dark[i + 1]));
            assert_eq!(b.count(pal::FIRE + 2), 0, "no flame on an unlit table");
            assert!(a.count(pal::FIRE + 2) >= 2, "two flames on a lit table at {t}");
            assert!(a.count(pal::PAPER) > b.count(pal::PAPER), "the wax sticks stand on the table at {t}");
        }
        assert_eq!(cell_of(&lit[tables[0] + 1]).count(pal::FIRE + 2), if t == 16 { 2 } else { 8 });
    }
    let flames = |r: &Room, candles| glows(r, 16, None, candles).iter().filter(|g| g.kind == GlowKind::Fire(Fire::Candle)).count();
    assert_eq!((flames(&r, true), flames(&r, false)), (8, 0), "a light for each flame");
    // A home's table has none, lit or not; the shrine's altar has two.
    assert_eq!(cell_of(&layers(&home(), 16, None, 0, None, true)[4]).count(pal::FIRE + 2), 0);
    assert_eq!(flames(&home(), true), 0);
    let s = shrine();
    assert_eq!(cell_of(&layers(&s, 16, None, 0, None, true)[1]).count(pal::FIRE + 2), 8, "two flames of 2 by 2 on the altar");
    assert_eq!(cell_of(&layers(&s, 16, None, 0, None, false)[1]).count(pal::FIRE + 2), 0);
    assert_eq!((flames(&s, true), flames(&s, false)), (2, 0));
}

#[test]
fn glows_are_where_the_art_is() {
    for r in [tavern(), home(), store(), workshop(), shrine(), every()] {
        for t in [16, 32] {
            for fire in [None, Some(Fire::Hearth), Some(Fire::Forge), Some(Fire::Embers)] {
                let lit = layers(&r, t, None, 3, fire, true);
                let glow = glows(&r, t, fire, true);
                let mut windows = 0;
                for g in &glow {
                    let &Glow { x, y, h, kind } = g;
                    match kind {
                        GlowKind::Fire(_) => {
                            assert!(lit[1..].iter().any(|l| emissive(at(l, x, y - h))), "{kind:?} at ({x}, {y} - {h}) is not on a flame at {t}");
                        }
                        GlowKind::Window => {
                            windows += 1;
                            let tx = x / t;
                            assert!(tx % 3 == 0 && (1..=r.w - 2).contains(&tx), "a window at column {tx}");
                            assert_eq!((x, y, h), (tx * t + t / 2, t, 3 * t / 4));
                        }
                    }
                }
                // The wall art has glass exactly where there are windows, and nowhere else.
                for tx in 1..r.w - 1 {
                    let glass = matches!(at(&lit[0], tx * t + t / 4, 5 * t / 16), pal::WINDOW | pal::WINDOW_LIT);
                    assert_eq!(glass, tx % 3 == 0, "the wall at column {tx} at {t}");
                }
                assert_eq!(windows, (1..r.w - 1).filter(|tx| tx % 3 == 0).count());
                // One fire glow for each hearth that burns, none otherwise.
                let hearths = r.things.iter().filter(|&&(f, _)| f == Furn::Hearth).count();
                let fires = glow.iter().filter(|g| matches!(g.kind, GlowKind::Fire(Fire::Hearth | Fire::Forge | Fire::Embers))).count();
                assert_eq!(fires, if fire.is_some() { hearths } else { 0 }, "the hearths' lights");
            }
        }
    }
}

#[test]
fn floor_and_layers_together_draw_what_room_with_drew() {
    for r in [tavern(), home(), store(), workshop(), shrine(), every()] {
        for t in [16, 32] {
            let (w, h) = ((r.w * t) as usize, (r.h * t) as usize);
            let area = (0, 0, w as i32, h as i32);
            let mut flat = platform::Frame::new(w, h);
            room_with(&mut Canvas::new(&mut flat), &r, (0, 0), t, area, None, 17);
            let mut deep = platform::Frame::new(w, h);
            {
                let mut c = Canvas::new(&mut deep);
                floor(&mut c, &r, (0, 0), t, area);
                crate::view::paint(&mut c, layers(&r, t, None, 17, Some(Fire::Hearth), false), (0, 0), t);
            }
            let wrong = flat.pixels.iter().zip(&deep.pixels).filter(|(a, b)| a != b).count();
            assert_eq!(wrong, 0, "room of {} pieces at {t}: {wrong} pixels differ", r.things.len());
        }
    }
}
