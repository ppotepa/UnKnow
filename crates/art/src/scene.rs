//! Small scenes for study: the same village corner at any native tile size, and a sheet of people.
//! Everything is placed in tiles, so the same layout stands at every size.

use crate::beasts::{self, Beast};
use crate::buildings::{self, Part};
use crate::cell::Cell;
use crate::effects::{self, Effect};
use crate::ground::{self, Ground};
use crate::people::{self, Accessory, Age, Build, BodyWear, Clothing, Facing, HairStyle, Held, HeadWear, Mood, Person, Action};
use crate::plants::{self, Plant};
use crate::things::{self, Thing};
use platform::Frame;
use present::{palette, ui, Canvas};

/// Copies the visible pixels of a cell onto the canvas with its corner at (x, y).
pub fn put(c: &mut Canvas, cell: &Cell, x: i32, y: i32) {
    for yy in 0..cell.h {
        for xx in 0..cell.w {
            let v = cell.px[(yy * cell.w + xx) as usize];
            if v != crate::CLEAR {
                c.pixel(x + xx, y + yy, v);
            }
        }
    }
}

/// A seed for the tile at a place: the same place always gets the same variation.
fn tile_seed(seed: u64, col: i32, row: i32) -> u64 {
    kernel::draw(seed, 91, col as u64, row as u64, 0)
}

/// The woodcutter of the scene: stocky, with an axe, a hat and a leather jerkin.
pub fn woodcutter() -> Person {
    Person {
        build: Build::Stocky,
        age: Age::Adult,
        skin: 1,
        hair_style: HairStyle::Short,
        hair: 2,
        beard: true,
        clothing: Clothing::Tunic,
        cloth: 3,
        held: Held::Axe,
        head: HeadWear::Hat,
        head_color: 1,
        body: BodyWear::Jerkin,
        accessory: Accessory::Pouch,
        mood: Mood::Neutral,
        blink: false,
        breath: false,
        action: Action::Walk,
        carrying: false,
        ..Person::from_seed(0)
    }
}

/// The second person of the scene: slight, long hair, a blue dress and a basket.
pub fn villager() -> Person {
    Person {
        build: Build::Slight,
        age: Age::Adult,
        skin: 2,
        hair_style: HairStyle::Long,
        hair: 5,
        beard: false,
        clothing: Clothing::Dress,
        cloth: 5,
        held: Held::Basket,
        head: HeadWear::Bare,
        head_color: 0,
        body: BodyWear::Nothing,
        accessory: Accessory::Scarf,
        mood: Mood::Neutral,
        blink: false,
        breath: false,
        action: Action::Walk,
        carrying: false,
        ..Person::from_seed(0)
    }
}

/// How many pixels tall the interface strip at the bottom is for a native size.
pub fn panel_height(size: i32) -> i32 {
    (2 * size + 12).max(52)
}

/// Draws the study scene into a frame with the day palette; `lines` are written in the interface strip.
pub fn study_scene(frame: &mut Frame, size: i32, seed: u64, lines: &[String]) {
    palette::apply(&palette::PALETTES[0], frame);
    let mut c = Canvas::new(frame);
    c.clear(palette::VOID);
    let (w, h) = c.size();
    let view_h = h - panel_height(size);
    let (cols, rows) = ((w + size - 1) / size, (view_h + size - 1) / size);
    for row in 0..rows {
        for col in 0..cols {
            let s = tile_seed(seed, col, row);
            put(&mut c, &ground::draw(Ground::Grass, s, size), col * size, row * size);
            if tile_seed(seed, col + 50, row) % 7 < 1 {
                put(&mut c, &plants::draw(Plant::Flower((s % 6) as u8), s, size), col * size, row * size);
            }
        }
    }
    wild(&mut c, size, seed, rows);
    village(&mut c, size, seed);
    c.fill(0, view_h, w, h - view_h, palette::VOID);
    interface(&mut c, size, seed, view_h, lines);
}

/// Trees and bushes standing about outside the village corner, so the whole view has a world in it.
fn wild(c: &mut Canvas, size: i32, seed: u64, rows: i32) {
    let width = c.width();
    let (tw, th) = plants::cell_size(Plant::Tree, size);
    for row in 0..rows {
        for col in 0..(width + size - 1) / size {
            let inside = (1..13).contains(&col) && row < 7;
            let r = tile_seed(seed, col + 200, row) % 40;
            if inside || r > 3 {
                continue;
            }
            let (x, y) = (col * size, row * size);
            if r == 0 {
                put(c, &plants::draw(Plant::Tree, r + col as u64, size), x + size / 2 - tw / 2, y + size - th + size / 12);
            } else {
                put(c, &plants::draw(Plant::Bush, r + row as u64, size), x, y + size / 4);
            }
        }
    }
}

/// The scene itself, twelve tiles wide and seven high, one tile in from the left.
fn village(c: &mut Canvas, size: i32, seed: u64) {
    let at = |col: i32, row: i32| ((col + 1) * size, row * size);
    let tile = |c: &mut Canvas, cell: Cell, col: i32, row: i32| {
        let (x, y) = at(col, row);
        put(c, &cell, x, y);
    };
    for col in 0..12 {
        let road = ground::draw(Ground::Road, tile_seed(seed, col, 40), size);
        tile(c, road, col, 4);
    }
    tile(c, ground::draw(Ground::Road, 77, size).transposed(), 7, 3);
    for (col, row) in (0..3).flat_map(|r| (0..3).map(move |cc| (cc, r + 5))).filter(|&(_, r)| r < 7) {
        tile(c, ground::draw(Ground::Water, tile_seed(seed, col, row), size), col, row);
    }
    for row in 1..3 {
        for col in 1..4 {
            tile(c, ground::draw(Ground::Field, tile_seed(seed, col, row), size), col, row);
        }
    }
    fence_ring(c, size, &at);
    house(c, size, seed, &at);
    for (cell, col, row) in [
        (things::draw(Thing::Barrel, 3, size), 9, 3),
        (plants::draw(Plant::Bush, 4, size), 5, 3),
        (effects::draw(Effect::Flame, 1, 1, size), 3, 5),
    ] {
        tile(c, cell, col, row);
    }
    let (tw, th) = plants::cell_size(Plant::Tree, size);
    let tree = plants::draw(Plant::Tree, 5, size);
    let (x, y) = at(10, 3);
    put(c, &tree, x + size / 2 - tw / 2, y + size - th + size / 12);
    for (col, row, who, facing) in [(5, 5, woodcutter(), Facing::Down), (8, 5, villager(), Facing::Right)] {
        let fig = people::figure(&who, facing, 0, 11 + col as u64, size);
        let (x, y) = at(col, row);
        put(c, &fig, x, y + size - fig.h + size / 16);
    }
    let boar = beasts::draw(Beast::Boar, 9, 1, size).mirrored();
    let (x, y) = at(10, 5);
    put(c, &boar, x, y + size - boar.h + size / 12);
}

/// A fence around the field: posts at the corners and along the sides.
fn fence_ring(c: &mut Canvas, size: i32, at: &dyn Fn(i32, i32) -> (i32, i32)) {
    for row in 0..4 {
        for col in 0..5 {
            let edge = row == 0 || row == 3 || col == 0 || col == 4;
            if !edge {
                continue;
            }
            let part = Part::Fence { north: row > 0, east: col < 4 && (row == 0 || row == 3), south: row < 3, west: col > 0 && (row == 0 || row == 3) };
            let (x, y) = at(col, row);
            put(c, &buildings::draw(part, 1, size), x, y);
        }
    }
}

/// A house: two rows of roof over a wall row with a window, a door, a window and a plain wall.
fn house(c: &mut Canvas, size: i32, seed: u64, at: &dyn Fn(i32, i32) -> (i32, i32)) {
    for col in 6..10 {
        for row in 0..2 {
            let (x, y) = at(col, row);
            put(c, &buildings::draw(Part::Roof, tile_seed(seed, col, row), size), x, y);
        }
    }
    let wall_row = [Part::Window { lit: false }, Part::Door, Part::Window { lit: false }, Part::Wall];
    for (i, part) in wall_row.iter().enumerate() {
        let (x, y) = at(6 + i as i32, 2);
        put(c, &buildings::draw(*part, tile_seed(seed, i as i32, 9), size), x, y);
    }
}

/// The interface strip: a panel with the portrait of the woodcutter and some lines of text.
fn interface(c: &mut Canvas, size: i32, seed: u64, y: i32, lines: &[String]) {
    let (w, h) = c.size();
    ui::panel(c, 0, y, w, h - y);
    let portrait = people::portrait(&woodcutter(), seed, 2 * size);
    put(c, &portrait, 6, y + 6);
    let mut ty = y + 8;
    for line in lines {
        c.text(2 * size + 16, ty, line, palette::INK, 1);
        ty += 10;
    }
}

/// A sheet of twelve people made from seeds, each figure beside its portrait, and a row of
/// the first person's walk and facings.
pub fn people_sheet(frame: &mut Frame, size: i32, seed: u64) {
    palette::apply(&palette::PALETTES[0], frame);
    let mut c = Canvas::new(frame);
    c.clear(palette::GRASS);
    let (fw, fh) = people::figure_size(size);
    let block_w = fw + 2 * size + 8;
    let block_h = (2 * size).max(fh) + 8;
    let across = (c.width() / block_w).max(1);
    for i in 0..12 {
        let who = Person::from_seed(kernel::draw(seed, 92, i as u64, 0, 0));
        let (x, y) = (4 + (i % across) * block_w, 4 + (i / across) * block_h);
        let s = kernel::draw(seed, 93, i as u64, 0, 0);
        put(&mut c, &people::figure(&who, Facing::Down, 0, s, size), x, y + block_h - 8 - fh);
        put(&mut c, &people::portrait(&who, s, 2 * size), x + fw + 2, y);
    }
    let who = Person::from_seed(kernel::draw(seed, 92, 3, 0, 0));
    let y = 8 + ((11 + across) / across) * block_h;
    let mut x = 4;
    for (facing, step) in [(Facing::Down, 0), (Facing::Down, 1), (Facing::Down, 3), (Facing::Up, 0), (Facing::Right, 0), (Facing::Right, 1), (Facing::Right, 2), (Facing::Right, 3), (Facing::Left, 0)] {
        put(&mut c, &people::figure(&who, facing, step, 1, size), x, y);
        x += fw + 4;
    }
    let (bw, _) = beasts::cell_size(size);
    x = 4;
    for b in beasts::ALL {
        put(&mut c, &beasts::draw(b, 2, 1, size), x, y + fh + 6);
        x += bw + 8;
    }
}
