//! The depth order of a frame: what a layer is, how a pile and a tile are painted, and the scene painted layer by layer.

use super::*;

/// How far above its base the board post reaches, at tile size 16: past the top of its tile.
pub(crate) const POST_HEIGHT: i32 = 20;

/// One thing in the depth order.
pub(crate) enum What {
    /// The standing part of a tile again: the tile, its variant, its mask, and its top in world pixels.
    Tile(Tile, u32, u8, i32),
    /// The bracket round a target, with its middle on the ground at the base.
    Ring,
    /// The board post; its base is the bottom of its tile.
    Post,
    /// A beast, with its age for the animation and its seed for its look; its base is the bottom of its tile.
    Beast(overmind::Beast, crate::beasts::BeastPose, u64, u64),
    /// A figure and the sign over its head (rows, ink, eighths grown), drawn with it.
    Person(crate::figures::Dress, Option<Sign>),
    /// A picture that may reach past its tile (a tree, a building, a prop, a lamp; decision 315): the cell and the
    /// foot pixel inside it. The layer's x and base are the foot in world pixels.
    Sprite(std::rc::Rc<art::Cell>, i32, i32),
}

/// The sign over a head: the pattern rows, the ink and how many eighths it has grown.
pub(crate) type Sign = (&'static [u8; 8], u8, i32);

/// A thing with the world y of its base (a tile's bottom edge, a figure's feet), a rank that
/// settles a tie (tiles, the ring, the post and beasts, people) and its world x (the left edge of a tile or
/// the post, the middle of a figure).
pub(crate) struct Layer {
    pub base: i32,
    pub rank: u8,
    pub x: i32,
    pub what: What,
}

impl Layer {
    /// The box (x, y, w, h) in world pixels that it can cover.
    pub(crate) fn bounds(&self, t: i32) -> (i32, i32, i32, i32) {
        let u = (t / 16).max(1);
        match self.what {
            // The arms of a broad build reach a column past the 10 of the body on each side.
            What::Person(..) => crate::figures::bounds(self.x, self.base, t),
            What::Post => (self.x, self.base - (POST_HEIGHT + 1) * u, t, (POST_HEIGHT + 1) * u),
            What::Tile(..) => (self.x, self.base - t, t, t),
            What::Ring => (self.x - 6 * u, self.base - 2 * u, 12 * u, 4 * u),
            // The boar's snout is a pixel left of its tile.
            // The sign over a beast reaches 2u + 4 pixels above its tile.
            What::Beast(..) => (self.x - t / 2 - u, self.base - t - (2 * u + 4), t + u, t + 2 * u + 4),
            What::Sprite(ref cell, fx, fy) => (self.x - fx, self.base - fy, cell.w, cell.h),
        }
    }
}

pub(super) fn overlaps(a: (i32, i32, i32, i32), b: (i32, i32, i32, i32)) -> bool {
    a.0 < b.0 + b.2 && b.0 < a.0 + a.2 && a.1 < b.1 + b.3 && b.1 < a.1 + a.3
}

/// A dropped item on the tile at (x, y): a shadow, and a few blocks in the colours of what it is.
pub(super) fn pile(c: &mut Canvas, v: pane::Rect, (x, y): (i32, i32), t: i32, item: world::items::Item) {
    use present::palette as pal;
    use world::items::Item;
    if !v.contains(x, y) || !v.contains(x + t - 1, y + t - 1) {
        return;
    }
    let u = (t / 16).max(1);
    let (main, edge) = match item {
        Item::Bread => (pal::CROP, pal::TRUNK),
        Item::Meat => (pal::ROOF, pal::ROOF_ALT),
        Item::Hide => (pal::DOOR, pal::TRUNK),
        Item::Wood => (pal::TRUNK, pal::DIRT),
        Item::Herbs => (pal::LEAF, pal::LEAF_ALT),
        Item::Knife | Item::Spear | Item::Bow => (pal::ROCK_LIGHT, pal::ROCK_DARK),
        Item::Jerkin | Item::Coat => (pal::TRUNK, pal::INK),
        Item::Draught | Item::Tonic => (pal::WATER, pal::WATER_ALT),
    };
    let (bx, by) = (x + 4 * u, y + 8 * u);
    c.fill(bx - u, by + 3 * u, 10 * u, u, pal::SHADE);
    c.fill(bx, by, 8 * u, 3 * u, edge);
    c.fill(bx + u, by - u, 6 * u, 3 * u, main);
    c.fill(bx + 2 * u, by - u, 2 * u, u, pal::PAPER);
}

/// Draws a scene: the list from the back to the front, with the ring on the ground. Outdoors the
/// ring is in the list (over the tiles, under whatever stands on its tile); indoors it is drawn
/// first, under every figure, as it always was.
pub(crate) fn paint_scene(c: &mut Canvas, indoors: bool, ring_at: Option<(i32, i32)>, mut list: Vec<Layer>, cam: (i32, i32), t: i32) {
    if let Some((x, y)) = ring_at {
        if indoors {
            ring(c, x - cam.0, y - cam.1, (t / 16).max(1));
        } else {
            list.push(Layer { base: y, rank: 1, x, what: What::Ring });
        }
    }
    paint(c, list, cam, t);
}

/// Draws the list from the back to the front.
/// The order in which a list is drawn: by base, then rank, then x. A stable sort, so ties keep the list's order.
pub(crate) fn order(list: &[Layer]) -> Vec<usize> {
    let mut idx: Vec<usize> = (0..list.len()).collect();
    idx.sort_by_key(|&i| (list[i].base, list[i].rank, list[i].x));
    idx
}

pub(crate) fn paint(c: &mut Canvas, list: Vec<Layer>, cam: (i32, i32), t: i32) {
    let u = (t / 16).max(1);
    for i in order(&list) {
        let l = &list[i];
        let (x, y) = (l.x - cam.0, l.base - cam.1);
        match &l.what {
            What::Person(f, sign) => {
                crate::figures::draw(c, x, y, t, f);
                if let Some((rows, ink, eighths)) = sign {
                    sign_box(c, x, y - 21 * t / 16 - 2, u, rows, *ink, pal::INK, *eighths);
                }
            }
            What::Ring => ring(c, x, y, u),
            What::Post => crate::beasts::board_post(c, x, y - t, t),
            What::Beast(b, pose, age, seed) => crate::beasts::posed(c, *b, *pose, *seed, x - t / 2, y - t, t, *age),
            What::Tile(tile, variant, mask, top) => paint_tile(c, *tile, (x, top - cam.1), t, *variant, *mask),
            What::Sprite(cell, fx, fy) => cell_over(c, x - fx, y - fy, cell),
        }
    }
}

/// Draws a tile again but for its ground, so that what is drawn under it shows round it.
/// One tile of the world at (x, y): the tile set's art, and for a gate the art crate's gate over its ground.
pub(super) fn tile_here(c: &mut Canvas, x: i32, y: i32, t: i32, tile: Tile, variant: u32, age: u64, mask: u8) {
    tiles::tile_joined(c, x, y, t, art(tile), variant, age, mask);
    if matches!(tile, Tile::Gate | Tile::GateOpen) {
        gate_over(c, x, y, t, tile == Tile::GateOpen, variant, mask);
    }
    if tile == Tile::Lamp {
        lamp_over(c, x, y, t);
    }
    // Roads, rivers and shores: the art crate's joint cell by the neighbour mask, over the flat tile.
    match tile {
        Tile::Path => joint_over(c, x, y, &joint(art::joint::Kind::Road, mask & 15, variant as u64, t), false),
        Tile::Water => {
            let m = mask & 15;
            // A channel (two sides joined or fewer) is a river; wider water has a shore.
            let kind = if m.count_ones() <= 2 { art::joint::Kind::River } else { art::joint::Kind::Shore };
            // The water keeps its ripples: the cell's water pixels are not painted, its banks and land are.
            joint_over(c, x, y, &joint(kind, m, variant as u64, t), true);
        }
        _ => {}
    }
}

thread_local! {
    /// The joint cells drawn so far, by key: a joint is drawn once, then its cell is reused.
    static JOINTS: std::cell::RefCell<art::joint::JointCache> = std::cell::RefCell::new(art::joint::JointCache::new());
}

/// The joint cell of a kind, mask, seed and size, from the cache (`art::joint::JointCache`).
fn joint(kind: art::joint::Kind, mask: u8, seed: u64, size: i32) -> std::rc::Rc<art::Cell> {
    JOINTS.with(|j| j.borrow_mut().get(kind, mask, seed, size))
}

/// An art `Cell` over the canvas with its top left at (x, y), see-through where it is clear.
pub(crate) fn cell_over(c: &mut Canvas, x: i32, y: i32, cell: &art::Cell) {
    for j in 0..cell.h {
        for i in 0..cell.w {
            let v = cell.px[(j * cell.w + i) as usize];
            if v != art::CLEAR {
                c.pixel(x + i, y + j, v);
            }
        }
    }
}

/// An art `Cell` over the canvas at (x, y); with `keep_water` its water pixels are left to the tile under it.
pub(super) fn joint_over(c: &mut Canvas, x: i32, y: i32, cell: &art::Cell, keep_water: bool) {
    for j in 0..cell.h {
        for i in 0..cell.w {
            let v = cell.px[(j * cell.w + i) as usize];
            if v != art::CLEAR && !(keep_water && (v == pal::WATER || v == pal::WATER_ALT)) {
                c.pixel(x + i, y + j, v);
            }
        }
    }
}

/// The gate of the art crate over its tile, turned to the fence line it stands in (`art::joint::gate`).
pub(super) fn gate_over(c: &mut Canvas, x: i32, y: i32, t: i32, open: bool, variant: u32, mask: u8) {
    let cell = art::joint::gate(mask, open, variant as u64, t);
    for j in 0..cell.h {
        for i in 0..cell.w {
            let v = cell.px[(j * cell.w + i) as usize];
            if v != art::CLEAR {
                c.pixel(x + i, y + j, v);
            }
        }
    }
}

/// A lamp on its tile: a post and a lantern box whose glass is the fire's flame colour, which keeps its brightness at
/// night (`palette::emissive`). A first drawing; the kinds of lamp come with the light of round 2.
pub(super) fn lamp_over(c: &mut Canvas, x: i32, y: i32, t: i32) {
    let s = |n: i32| n * t / 16;
    c.fill(x + s(7), y + s(5), s(2).max(1), s(10), pal::WOOD);
    c.fill(x + s(5), y + s(14), s(6), s(2).max(1), pal::WOOD + 1);
    c.fill(x + s(5), y + s(1), s(6), s(5), pal::INK);
    c.fill(x + s(6), y + s(2), s(4), s(3), pal::FIRE + 1);
    c.fill(x + s(6), y, s(4), s(1).max(1), pal::WOOD);
}

/// A standing tile drawn again in the depth order: a tile with ground colours is its cached standing cell
/// (`standing`, the same cell the shadows and the cover read), the rest is drawn as it is.
fn paint_tile(c: &mut Canvas, tile: Tile, (x, y): (i32, i32), t: i32, variant: u32, mask: u8) {
    if ground(tile).is_empty() {
        tile_here(c, x, y, t, tile, variant, 0, mask);
        return;
    }
    standing((tile as u8, variant, mask, t), t, t, ground(tile), |s| tile_here(s, 0, 0, t, tile, variant, 0, mask), |cell, _| {
        cell_over(c, x, y, cell)
    });
}

/// How many standing cells the silhouettes keep before they start again.
const SILHOUETTE_LIMIT: usize = 512;

/// The key of a post's silhouette: it has no tile kind, so its kind is the largest byte.
const POST_KIND: u8 = u8::MAX;

/// The posts and standing tiles drawn for silhouettes, by kind, variant, mask and size, each with the
/// age of its last use.
#[derive(Default)]
struct Silhouettes {
    cells: std::collections::BTreeMap<(u8, u32, u8, i32), (u64, art::Cell)>,
    next: u64,
}

thread_local! {
    static SILHOUETTES: std::cell::RefCell<Silhouettes> = Default::default();
}

/// The cell of what a layer draws, and its foot: the cell pixel at the layer's world (x, base). A figure
/// and a beast come from their own caches; a post or a standing tile is drawn once here. A ring has none.
pub(crate) fn silhouette<R>(l: &Layer, t: i32, f: impl FnOnce(&art::Cell, (i32, i32)) -> R) -> Option<R> {
    let u = (t / 16).max(1);
    match &l.what {
        What::Ring => None,
        What::Sprite(cell, fx, fy) => Some(f(cell, (*fx, *fy))),
        What::Person(d, _) => Some(crate::figures::with_cell(d, t, f)),
        // Posed at the tile's left edge, its picture's bottom on the tile's bottom edge (`paint`), so the
        // foot is the cell's bottom-left corner.
        What::Beast(b, pose, age, seed) => Some(crate::beasts::with_cell(*b, *pose, *seed, t, *age, |cell, _| f(cell, (t / 2, cell.h)))),
        What::Post => {
            let h = (POST_HEIGHT + 1) * u;
            Some(standing((POST_KIND, 0, 0, t), t, h, &[], |c| crate::beasts::board_post(c, 0, h - t, t), f))
        }
        What::Tile(tile, variant, mask, _) => {
            let key = (*tile as u8, *variant, *mask, t);
            Some(standing(key, t, t, ground(*tile), |c| tile_here(c, 0, 0, t, *tile, *variant, 0, *mask), f))
        }
    }
}

/// Runs `f` on a `w` by `h` cell that `draw` paints on a clear background, with its foot at the bottom
/// edge. The colours of `ground` and the background it leaves are clear, so only the standing part
/// casts. Drawn once per key.
fn standing<R>(
    key: (u8, u32, u8, i32),
    w: i32,
    h: i32,
    ground: &[u8],
    draw: impl FnOnce(&mut Canvas),
    f: impl FnOnce(&art::Cell, (i32, i32)) -> R,
) -> R {
    SILHOUETTES.with(|s| {
        let mut s = s.borrow_mut();
        let s = &mut *s;
        s.next += 1;
        let age = s.next;
        if !s.cells.contains_key(&key) {
            if s.cells.len() >= SILHOUETTE_LIMIT {
                crate::view::sprites::evict_half(&mut s.cells);
            }
            let mut frame = platform::Frame::new(w as usize, h as usize);
            {
                let mut c = Canvas::new(&mut frame);
                c.clear(art::CLEAR);
                draw(&mut c);
            }
            let px = frame.pixels.iter().map(|&v| if ground.contains(&v) { art::CLEAR } else { v }).collect();
            s.cells.insert(key, (age, art::Cell { w, h, px }));
        }
        let entry = s.cells.get_mut(&key).expect("the cell was just kept");
        entry.0 = age;
        f(&entry.1, (0, h))
    })
}

#[cfg(test)]
mod silhouette_tests {
    use super::*;

    fn at(what: What) -> Layer {
        Layer { base: 100, rank: 0, x: 50, what }
    }

    #[test]
    fn every_kind_of_layer_has_a_silhouette_but_the_ring() {
        let t = 32;
        let g = crate::game::Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() }, 32);
        let dress = crate::figures::Dress {
            who: crate::figures::of(&g, g.player),
            seed: crate::figures::seed_of(g.player),
            facing: art::people::Facing::Down,
            step: 0,
        };
        let sil = |l: &Layer| silhouette(l, t, |c, f| (c.w, c.h, f));
        assert_eq!(sil(&at(What::Ring)), None);
        assert_eq!(sil(&at(What::Sprite(std::rc::Rc::new(art::Cell::filled(4, 6, 1)), 2, 3))), Some((4, 6, (2, 3))));
        // The post reaches 21 units (2 px each at this size) up from its base; its foot is the bottom edge.
        assert_eq!(sil(&at(What::Post)), Some((32, 42, (0, 42))));
        assert_eq!(sil(&at(What::Tile(Tile::Rock, 0, 0, 68))), Some((32, 32, (0, 32))));
        assert_eq!(sil(&at(What::Beast(overmind::Beast::Boar, crate::beasts::BeastPose::Idle, 0, 1))), Some((32, 21, (16, 21))));
        let (w, h, foot) = sil(&at(What::Person(dress, None))).expect("a figure has a silhouette");
        assert!(w > 0 && h > 0 && foot.0 >= 0 && foot.0 < w && foot.1 >= 0 && foot.1 <= h);
    }

    /// A person north of a table is behind it, one south of it (or on its tile) in front of it, and the back
    /// wall's strip is under all of them (the depth list of a room, `interior::layers`).
    #[test]
    fn a_person_north_of_a_table_is_behind_it() {
        let t = 32;
        let g = crate::game::Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() }, 32);
        let dress = crate::figures::Dress {
            who: crate::figures::of(&g, g.player),
            seed: crate::figures::seed_of(g.player),
            facing: art::people::Facing::Down,
            step: 0,
        };
        let room = crate::room::Room { place: kernel::PlaceId(7), w: 9, h: 7, door: 4, things: vec![(crate::room::Furn::Table, world::Pos::new(4, 4))], spots: Vec::new() };
        let mut list = crate::interior::layers(&room, t, None, 0, None, false);
        let (strip, table) = (0, list.len() - 1);
        // Feet on the bottom edge of the tile row 3 (north of the table), 4 (on its tile) and 5 (south of it).
        let people: Vec<usize> = (4..=6).map(|bottom| {
            list.push(Layer { base: bottom * t, rank: 3, x: 4 * t + t / 2, what: What::Person(dress, None) });
            list.len() - 1
        }).collect();
        let (north, on, south) = (people[0], people[1], people[2]);
        let at = |i: usize| order(&list).iter().position(|&k| k == i).expect("every layer is in the order");
        assert!(at(strip) < at(north) && at(north) < at(table), "a person north of the table is drawn before it");
        assert!(at(table) < at(on), "a person on the table's own row stands in front of it");
        assert!(at(table) < at(south), "a person south of the table is drawn after it");
    }
}
