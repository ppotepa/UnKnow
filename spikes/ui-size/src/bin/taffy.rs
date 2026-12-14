//! Layout only: a window of a title, tabs, a body of two columns and a footer, in flexbox.
#[path = "../out.rs"]
mod out;
use taffy::prelude::*;
fn main() {
    let mut t: TaffyTree<()> = TaffyTree::new();
    let h = |v: f32| Style { size: Size { width: Dimension::auto(), height: Dimension::length(v) }, ..Default::default() };
    let g = Style { flex_grow: 1.0, ..Default::default() };
    let title = t.new_leaf(h(16.0)).unwrap();
    let tabs = t.new_leaf(h(18.0)).unwrap();
    let left = t.new_leaf(Style { size: Size { width: Dimension::length(150.0), height: Dimension::auto() }, ..Default::default() }).unwrap();
    let right = t.new_leaf(g.clone()).unwrap();
    let body = t.new_with_children(g, &[left, right]).unwrap();
    let foot = t.new_leaf(h(14.0)).unwrap();
    let win = t.new_with_children(Style { flex_direction: FlexDirection::Column, size: Size { width: Dimension::length(580.0), height: Dimension::length(390.0) }, ..Default::default() }, &[title, tabs, body, foot]).unwrap();
    let w = 640.0 + out::arg_n() as f32;
    t.compute_layout(win, Size { width: AvailableSpace::Definite(w), height: AvailableSpace::Definite(480.0) }).unwrap();
    let mut px = vec![0u8; 640 * 480];
    for n in [title, tabs, left, right, foot] {
        let l = t.layout(n).unwrap();
        let (x, y) = (l.location.x as usize, l.location.y as usize);
        px[(y * 640 + x).min(640 * 480 - 1)] = l.size.width as u8;
    }
    out::save(&px);
}
