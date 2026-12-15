//! The layers of a figure or a portrait. Each layer is a cell of the picture's size, drawn from one
//! part of the person's description; they are painted in `ORDER`, bottom first, and a later layer
//! covers an earlier one wherever it is not see-through.

use crate::cell::{Cell, Pen, CLEAR};

/// One layer of a picture, in the order it is painted.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Layer {
    /// Bare skin: the head, the neck and the hands.
    Skin,
    /// Beard, eyes, nose and the marks of age. The eyes are the face's: no layer above it covers them.
    Face,
    /// The expression over the face: brows and mouth, as the mood draws them.
    Expression,
    /// Hair behind the head and on it.
    Hair,
    /// The garment, the sleeves and the legs.
    Clothing,
    /// Leather or mail worn over the garment.
    Armour,
    /// A hat, a helmet or a hood.
    Headwear,
    /// What is worn besides: a scarf, a pouch.
    Accessory,
    /// The item in the hand, always the last thing drawn.
    Held,
}

/// The painting order, bottom first.
pub const ORDER: [Layer; 9] = [
    Layer::Skin,
    Layer::Face,
    Layer::Expression,
    Layer::Hair,
    Layer::Clothing,
    Layer::Armour,
    Layer::Headwear,
    Layer::Accessory,
    Layer::Held,
];

/// The size of a layer's cell and the grid its pen draws on: `uw` by `uh` units.
#[derive(Clone, Copy)]
pub struct Canvas {
    pub w: i32,
    pub h: i32,
    pub uw: i32,
    pub uh: i32,
}

impl Canvas {
    /// A see-through cell of this size.
    pub fn cell(&self) -> Cell {
        Cell::new(self.w, self.h)
    }

    /// A pen over a cell of this canvas.
    pub fn pen<'a>(&self, cell: &'a mut Cell) -> Pen<'a> {
        Pen::new(cell, self.uw, self.uh)
    }
}

/// Paints the layers in the order given onto a see-through cell of `w` by `h` pixels.
pub fn compose(parts: &[(Layer, Cell)], w: i32, h: i32) -> Cell {
    let mut out = Cell::new(w, h);
    for (_, c) in parts {
        out.blit(c, 0, 0);
    }
    out
}

/// The same layer moved down by `dy` pixels: the sway of the upper body in a walk.
pub fn shifted(c: &Cell, dy: i32) -> Cell {
    let mut out = Cell::new(c.w, c.h);
    out.blit(c, 0, dy);
    out
}

/// Paints what lies behind a part of the body into `layer`: the pixels of `back` that `front`
/// leaves see-through. Hair and hoods behind the head stop at the head's edge this way.
pub fn behind(layer: &mut Cell, back: &Cell, front: &Cell) {
    for y in 0..back.h {
        for x in 0..back.w {
            let v = back.get(x, y);
            if v != CLEAR && front.get(x, y) == CLEAR {
                layer.set(x, y, v);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_later_layer_covers_an_earlier_one_where_it_is_not_clear() {
        let mut low = Cell::filled(2, 1, 1);
        low.set(1, 0, CLEAR);
        let mut high = Cell::new(2, 1);
        high.set(0, 0, 2);
        let out = compose(&[(Layer::Skin, low), (Layer::Held, high)], 2, 1);
        assert_eq!(out.px, vec![2, CLEAR]);
    }

    #[test]
    fn behind_keeps_only_what_the_front_leaves_clear() {
        let back = Cell::filled(2, 1, 7);
        let mut front = Cell::new(2, 1);
        front.set(0, 0, 3);
        let mut layer = Cell::new(2, 1);
        behind(&mut layer, &back, &front);
        assert_eq!(layer.px, vec![CLEAR, 7]);
    }
}
