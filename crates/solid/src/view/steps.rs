//! Both layers as far as nothing in them moves, some rows at a time (`parts`, `colours` and `develop` of the mock-up's
//! `View`).
use super::areas::joined;
use super::seen::seen_by;
use super::{Sight, View};
use crate::crew;
use crate::fill::Fill;
use crate::finish::{Finish, Frame};
use crate::layer::{Area, Layer};
use crate::mesh::Stuff;
use crate::paint;
use crate::palette::{Palette, PaletteChoice, PaletteUse, Seen};
use crate::world::{Lump, World};
use std::sync::Arc;

/// Where the work on a picture stands. It does not borrow the view, so that a game can keep it between two frames and
/// go on with `View::advance`.
pub struct Work {
    /// Rows worked out at a time.
    rows: usize,
    /// Who will be drawn, for a palette made from what is seen.
    who: Option<Arc<World>>,
    at: Step,
}
#[derive(Clone, Copy)]
enum Step {
    /// The still layer: keys, ids and distances.
    Still,
    /// The live layer: the same.
    Live,
    /// The colours of the still layer from this row on.
    StillRows(usize),
    /// The colours of this box of the live layer, from this row of the box on.
    LiveRows(usize, usize),
    /// Finish and palettes.
    Last,
    Done,
}

/// The steps of a picture as an iterator: each gives how much is done, 0 to 1.
pub struct Parts<'a> {
    view: &'a mut View,
    work: Work,
}
impl Iterator for Parts<'_> {
    type Item = f64;
    fn next(&mut self) -> Option<f64> {
        self.view.advance(&mut self.work)
    }
}

/// Paints a box of the picture before it is made small into the layer's `raw`.
pub(super) fn paint_area(layer: &mut Layer, sight: &Sight, area: Area) {
    let mut raw = std::mem::take(&mut layer.raw);
    let row = layer.gw * 4;
    paint::paint(layer, sight, area, &mut raw[area[1] * row..(area[3] + 1) * row]);
    layer.raw = raw;
}

impl View {
    /// Both layers as far as nothing in them moves, `rows` rows at a time. `who`: who will be drawn, for a palette made
    /// from what is seen.
    pub fn parts(&mut self, rows: usize, who: Option<Arc<World>>) -> Parts<'_> {
        Parts { work: self.start(rows, who), view: self }
    }
    /// The same work, to be carried on with `advance`.
    pub fn start(&self, rows: usize, who: Option<Arc<World>>) -> Work {
        Work { rows: rows.max(1), who, at: Step::Still }
    }
    /// The whole still picture at once.
    pub fn draw(&mut self, who: Option<Arc<World>>) -> &mut View {
        self.parts(usize::MAX, who).for_each(drop);
        self
    }
    /// One more step of the work; gives how much is done, or `None` when nothing was left to do.
    pub fn advance(&mut self, work: &mut Work) -> Option<f64> {
        if self.no_picture() {
            work.at = Step::Done;
        } else if !matches!(work.at, Step::Done) && self.sight.movers.is_some() {
            // No shadows of those who move in the still picture, also when some moved between two steps. The mock-up's page
            // takes them off the lamps before every step (`step` of `page.js`); its `View.parts` alone would paint them in.
            self.restore();
        }
        loop {
            match work.at {
                Step::Still => {
                    self.fill_still();
                    work.at = Step::Live;
                    return Some(0.0);
                }
                Step::Live => {
                    self.fill_live();
                    work.at = Step::StillRows(0);
                    return Some(0.05);
                }
                Step::StillRows(y) if y < self.still.rows => {
                    let a = &mut self.still;
                    let step = work.rows.div_ceil(a.k);
                    let e = a.rows.min(y.saturating_add(step)) - 1;
                    paint_area(a, &self.sight, [0, y * a.k, a.gw - 1, (e + 1) * a.k - 1]);
                    self.watch.inspect(|w| w("still, painter"));
                    a.shrink(y, e);
                    self.watch.inspect(|w| w("still, made small"));
                    work.at = Step::StillRows(y.saturating_add(step));
                    return Some(0.05 + 0.8 * (e + 1) as f64 / a.rows as f64);
                }
                Step::StillRows(_) => work.at = Step::LiveRows(0, 0),
                Step::LiveRows(n, row) => match self.live.boxes.get(n).copied() {
                    None => work.at = Step::Last,
                    Some(b) if b[1] + row > b[3] => work.at = Step::LiveRows(n + 1, 0),
                    Some(b) => {
                        let y = b[1] + row;
                        paint_area(&mut self.live, &self.sight, [b[0], y, b[2], b[3].min(y.saturating_add(work.rows - 1))]);
                        self.told("live, painter");
                        work.at = Step::LiveRows(n, row.saturating_add(work.rows).min(b[3] + 1));
                        return Some(0.9);
                    }
                },
                Step::Last => {
                    self.develop(work.who.as_deref());
                    self.still.leaves = None;
                    self.still.known.clear();
                    self.live.known.clear();
                    work.at = Step::Done;
                    return Some(1.0);
                }
                Step::Done => return None,
            }
        }
    }

    pub(super) fn fill_still(&mut self) {
        self.sharpen();
        self.told("finer map of the sun");
        let (a, s, hidden, bare) = (&mut self.still, &self.sight, &self.hidden, self.bare);
        let world: &World = &s.world;
        let hide = |p: usize, m: usize| hidden[p] || bare && world.mats[m].kind == Stuff::Leaf;
        let skip: Option<&dyn Fn(usize, usize) -> bool> = if bare || hidden.contains(&true) { Some(&hide) } else { None };
        let lens = a.t.clone();
        let (w, h) = (a.w, a.h);
        let fill = |only| Fill { world, lumps: &world.lumps, lens: &lens, w, h, mark: 0, skip, near: None, only: Some(only) };
        let (used, unused) = (|l: &Lump| l.useful, |l: &Lump| !l.useful);
        fill(&unused).run_on(self.threads, &mut self.scratch, true, &mut a.key, Some(&mut a.ids));
        self.watch.inspect(|w| w("still, fill"));
        let (mut key, mut ids) = (std::mem::take(&mut a.key), std::mem::take(&mut a.ids));
        if world.use_from < usize::MAX {
            // what can be used is no part of this picture, but its corners darken the floor round it: it is drawn for
            // these alone, and the rows it may touch are put back
            let fill = fill(&used);
            fill.place(self.threads, &mut self.scratch, true);
            let rows = fill.rows(&self.scratch);
            let rows = rows.start * w..rows.end * w;
            let before = (key[rows.clone()].to_vec(), ids[rows.clone()].to_vec());
            fill.placed(self.threads, &self.scratch, false, &mut key, Some(&mut ids));
            a.outline_used(&key, &ids);
            key[rows.clone()].copy_from_slice(&before.0);
            ids[rows].copy_from_slice(&before.1);
        } else {
            a.outline_used(&key, &ids);
        }
        (a.key, a.ids) = (key, ids);
        a.outline(s, [0, 0, a.gw - 1, a.gh - 1]);
        self.told("still, outline and corners");
    }

    fn fill_live(&mut self) {
        let (b, s, hidden) = (&mut self.live, &self.sight, &self.hidden);
        let world: &World = &s.world;
        let hide = |p: usize, _m: usize| hidden[p];
        let skip: Option<&dyn Fn(usize, usize) -> bool> = if hidden.contains(&true) { Some(&hide) } else { None };
        let mut fill = |useful: bool| {
            let only = |l: &Lump| l.useful == useful;
            let fill = Fill { world, lumps: &world.lumps, lens: &b.t, w: b.w, h: b.h, mark: 0, skip, near: None, only: Some(&only) };
            fill.run_on(self.threads, &mut self.scratch, !useful, &mut b.key0, Some(&mut b.ids0))
        };
        fill(false);
        let touched = fill(true).into_iter().filter(|(_, t)| t.any());
        let boxes = joined(touched.map(|(_, t)| b.area([t.x0, t.y0, t.x1, t.y1], 3)).collect());
        self.watch.inspect(|w| w("live, fill"));
        // only boxes are ever painted in this layer
        for [x0, y0, x1, y1] in std::mem::replace(&mut b.boxes, boxes) {
            for y in y0..=y1 {
                b.raw[(y * b.gw + x0) * 4..(y * b.gw + x1 + 1) * 4].fill(0.0);
            }
        }
        let some = crew::rows_of(crew::worth(self.threads, b.w * b.h, 500_000), b.h) * b.w;
        let jobs = b.key.chunks_mut(some).zip(b.key0.chunks(some)).zip(b.ids.chunks_mut(some).zip(b.ids0.chunks(some)));
        crew::each(self.threads, jobs.collect(), || (), |_, ((key, key0), (ids, ids0))| {
            key.copy_from_slice(key0);
            ids.copy_from_slice(ids0);
        });
        b.outline(s, [0, 0, b.cols - 1, b.rows - 1]);
        b.touched.clear();
        b.bodies.clear();
        for layer in [&mut self.still, &mut self.live] {
            paint::prepare(layer, &self.sight);
        }
        self.told("live, outline");
    }

    /// Makes finish and palettes anew and shows the colours of both layers through them. Call it when only these have
    /// changed; what moves is drawn again after it.
    pub fn develop(&mut self, who: Option<&World>) {
        self.colours(who);
        for l in [&mut self.still, &mut self.live] {
            l.develop();
            l.touched.clear();
        }
        self.told("to the picture");
    }
    /// Finish and palettes, from the light alone.
    fn colours(&mut self, who: Option<&World>) {
        let (a, b, much) = (&mut self.still, &mut self.live, self.sight.stand_out);
        let finish = Finish::new(&a.style, a.colours(), a.cols, a.rows, Frame::default());
        let frame = Frame { glow: finish.for_live(much), weight: 1.0 - much, ..Frame::default() };
        b.finish = Some(Finish::new(&b.style, b.colours(), b.cols, b.rows, frame));
        a.finish = Some(finish);
        self.watch.inspect(|w| w("finish"));
        let made = |choice: &PaletteChoice, layers: &[&Layer]| {
            let seen = if choice.from == PaletteUse::Scene { seen_by(layers, who, self.sight.close.skins) } else { Seen::default() };
            Palette::made(self.threads, choice, &seen)
        };
        let [first, second] = &self.palettes;
        if self.one_palette {
            a.palette = made(first, &[a, b]);
            b.palette = a.palette.clone();
        } else {
            a.palette = made(first, &[a]);
            b.palette = made(second, &[b]);
        }
        self.told("palette");
    }
}
