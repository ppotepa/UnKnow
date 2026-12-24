//! The pictures of the depth list (decision 342), drawn once and kept: a key names what is drawn and at what tile
//! size, the cell is shared by every frame that shows it. The cache is bounded by the bytes of its pixels; when full
//! the half used least recently is dropped, so what is in view (used every frame) is kept and drawn again at most once.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

/// What a cached picture is: the generator's own description of it and the tile size it is drawn for.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(crate) enum SpriteKey {
    /// A tree of the world.
    Tree(art::plants::TreeSpec, i32),
    /// A building: its place, its facade, its footprint in tiles and the tile size.
    Building(u32, art::buildings::FacadeArt, u8, u8, i32),
    /// Any other picture: a generator's number, its own seed or description, and the tile size.
    Other(u16, u64, i32),
    /// A piece of a room's furniture (its kind as a number, 255 for the back wall's strip), a number that tells its
    /// rectangles (details, wares) apart, the look of its fire and candles (0 none, 1 to 4 the flame's frame, 5
    /// embers, plus 128 for lit candles), and the tile size.
    Furn(u8, u64, u8, i32),
}

/// A picture set in the world: its foot in world pixels, the cell, and the foot pixel inside the cell. The
/// coordinator puts each into the depth list as `What::Sprite`.
#[derive(Clone, Debug)]
pub(crate) struct Placed {
    pub x: i32,
    pub y: i32,
    pub cell: Rc<art::Cell>,
    pub fx: i32,
    pub fy: i32,
}

/// The most pixels kept, in bytes: the trees, buildings, props and furniture of a view at a tile of 64 take far less.
const BYTES: usize = 64 << 20;

struct Store {
    cells: BTreeMap<SpriteKey, (u64, Rc<art::Cell>)>,
    next: u64,
    bytes: usize,
}

thread_local! {
    static STORE: RefCell<Store> = const { RefCell::new(Store { cells: BTreeMap::new(), next: 0, bytes: 0 }) };
}

/// Drops the older half of a cache by the age of its last use, so that what is in use stays.
pub(crate) fn evict_half<K: Ord, V>(cells: &mut BTreeMap<K, (u64, V)>) {
    let mut ages: Vec<u64> = cells.values().map(|v| v.0).collect();
    ages.sort_unstable();
    let cut = ages[ages.len() / 2];
    cells.retain(|_, v| v.0 >= cut);
}

/// The picture for `key` if it is kept, never drawn here. The ask counts as a use of the picture.
pub(crate) fn kept(key: SpriteKey) -> Option<Rc<art::Cell>> {
    STORE.with(|s| {
        let mut s = s.borrow_mut();
        let age = s.next;
        s.next += 1;
        let entry = s.cells.get_mut(&key)?;
        entry.0 = age;
        Some(entry.1.clone())
    })
}

/// The picture for `key`, drawn by `draw` the first time. Each ask counts as a use of the picture.
pub(crate) fn sprite(key: SpriteKey, draw: impl FnOnce() -> art::Cell) -> Rc<art::Cell> {
    STORE.with(|s| {
        let mut s = s.borrow_mut();
        let age = s.next;
        s.next += 1;
        if let Some(entry) = s.cells.get_mut(&key) {
            entry.0 = age;
            return entry.1.clone();
        }
        let cell = Rc::new(draw());
        while s.bytes + cell.px.len() > BYTES && s.cells.len() > 1 {
            evict_half(&mut s.cells);
            s.bytes = s.cells.values().map(|v| v.1.px.len()).sum();
        }
        s.bytes += cell.px.len();
        s.cells.insert(key, (age, cell.clone()));
        cell
    })
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_is_drawn_once_and_shared() {
        let mut drawn = 0;
        let key = SpriteKey::Other(1, 7, 16);
        let a = sprite(key, || {
            drawn += 1;
            art::Cell::new(2, 2)
        });
        let b = sprite(key, || unreachable!("drawn twice"));
        assert_eq!(drawn, 1);
        assert!(Rc::ptr_eq(&a, &b));
    }
}
