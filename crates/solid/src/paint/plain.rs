//! Slopes as numbers: what a picture has to keep of its triangles so that shadows can be laid over it later, when the
//! world it was drawn from is gone. A small world with a triangle for each slope stands in for it.
use super::painter::Painter;
use super::surface::Faces;
use crate::crew;
use crate::layer::{Area, Layer};
use crate::math::{unit, V3};
use crate::mesh::{Material, Stuff};
use crate::view::Sight;
use crate::world::World;
use std::sync::{Arc, OnceLock};

/// Steps along each side of the square the slopes are laid out on.
const SIDE: usize = 128;
/// What shows through the light: nothing, grass, leaves.
const KINDS: [Stuff; 3] = [Stuff::Earth, Stuff::Grass, Stuff::Leaf];
/// The number of a point that shows no triangle.
pub(crate) const NOTHING: u16 = u16::MAX;

/// The slopes from the top of a ball to its foot, laid out on a square with the top in its middle.
fn number(n: V3, kind: usize) -> u16 {
    let s = n[0].abs() + n[1].abs() + n[2].abs();
    let (mut u, mut v) = (n[0] / s, n[2] / s);
    if n[1] < 0.0 {
        (u, v) = ((1.0 - v.abs()) * u.signum(), (1.0 - u.abs()) * v.signum());
    }
    let on = |v: f64| ((v * 0.5 + 0.5) * (SIDE - 1) as f64).round().clamp(0.0, (SIDE - 1) as f64) as usize;
    ((kind * SIDE + on(v)) * SIDE + on(u)) as u16
}
/// Whether the point of a number shows leaves, which the wind moves.
pub(crate) fn is_leaf(number: u16) -> bool {
    number != NOTHING && usize::from(number) >= 2 * SIDE * SIDE
}
fn slope(i: usize) -> V3 {
    let of = |i: usize| i as f64 / (SIDE - 1) as f64 * 2.0 - 1.0;
    let (u, v) = (of(i % SIDE), of(i / SIDE % SIDE));
    let y = 1.0 - u.abs() - v.abs();
    if y >= 0.0 {
        unit([u, y, v])
    } else {
        unit([(1.0 - v.abs()) * u.signum(), y, (1.0 - u.abs()) * v.signum()])
    }
}
/// The world that stands in: the triangle `number` has that slope and lets light through as it said.
pub(crate) fn stand_ins() -> Arc<World> {
    static WORLD: OnceLock<Arc<World>> = OnceLock::new();
    WORLD.get_or_init(|| Arc::new(made())).clone()
}
fn made() -> World {
    let mut w = World::new();
    w.mats = KINDS.iter().enumerate().map(|(base, &kind)| Material { c: [128.0; 3], kind, tex: None, weight: 1.0, glow: 0.0, always: false, through: false, base }).collect();
    w.part_tag.push(String::new());
    for i in 0..SIDE * SIDE * KINDS.len() {
        let n = slope(i);
        // two ways across the slope, any will do
        let a = unit(if n[1].abs() < 0.9 { [n[2], 0.0, -n[0]] } else { [0.0, -n[2], n[1]] });
        let b = [n[1] * a[2] - n[2] * a[1], n[2] * a[0] - n[0] * a[2], n[0] * a[1] - n[1] * a[0]];
        for p in [[0.0; 3], a, b] {
            w.i.push((w.v.len() / 8) as u32);
            w.v.extend([p[0], p[1], p[2], n[0], n[1], n[2], 0.0, 0.0].map(|v| v as f32));
        }
        w.tm.push((i / (SIDE * SIDE)) as u16);
        w.tp.push(0);
    }
    w
}

/// The numbers of the slopes at the middles of the points of an area.
pub(crate) fn slopes(layer: &Layer, sight: &Sight, [x0, y0, x1, y1]: Area) -> Vec<u16> {
    let painter = Painter::new(layer, sight, true);
    let (cols, f) = (x1 + 1 - x0, layer.k * layer.q);
    let mut out = vec![NOTHING; cols * (y1 + 1 - y0)];
    let some = crew::rows_of(crew::worth(layer.threads, out.len(), 4000), y1 + 1 - y0);
    crew::each(layer.threads, out.chunks_mut(some * cols).enumerate().collect(), Faces::default, |faces, (n, out)| {
        for (i, to) in out.iter_mut().enumerate() {
            let (x, y) = ((x0 + i % cols) * f + (f >> 1), (y0 + n * some + i / cols) * f + (f >> 1));
            let o = y * layer.w + x;
            if let Some((n, kind)) = painter.slope_at(faces, x, y, o) {
                *to = number(n, KINDS.iter().position(|k| *k == kind).unwrap_or(0));
            }
        }
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_gives_its_slope_back() {
        for i in 0..400 {
            let (a, b) = (f64::from(i) * 2.39996, f64::from(i) / 200.0 - 1.0);
            let r = (1.0 - b * b).sqrt();
            let n = [r * a.cos(), b, r * a.sin()];
            let got = slope(usize::from(number(n, 2)));
            let close = n[0] * got[0] + n[1] * got[1] + n[2] * got[2];
            assert!(close > 0.9995, "{n:?} {got:?}");
            assert_eq!(stand_ins().tm[usize::from(number(n, 2))], 2);
        }
    }
}
