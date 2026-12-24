//! Stairs from a floor up to the next: one straight flight, or two with a landing at a quarter turn.
//!
//! They go up from the front (+z) toward the back, and their middle is the middle of the floor they take. The top tread
//! is level with the floor above, so the whole box belongs into the well of that floor. Steps are 16 to 20 cm high, as
//! even as they can be. `long` is the floor taken from front to back; a short one makes the flight steep, and a flight
//! with less than [`FOOTHOLD`] a step is open between the treads, as a ladder is.
use super::parts::{cut_board, shades};
use super::{G, WOOD};
use crate::kinds::{range, Choice, Kind};
use crate::street::parts::worn;
use solid::math::{clamp, round};
use solid::{BeamOpt, BoxMats, BoxOpt, Draw, Kit, LatheOpt, Val};

/// The height of a step the number of steps is chosen for.
const STEP: f64 = 0.18;
/// How thick a tread is, how far it stands out over its riser, and how thick a riser is.
const TREAD: f64 = 0.04;
const NOSE: f64 = 0.025;
const RISER: f64 = 0.02;
/// How thick the strings are: the boards on both sides that hold the treads.
const STRING: f64 = 0.045;
/// The thickness of a post of the rail.
const POST: f64 = 0.075;
/// The rail over the line of the treads' edges.
const HAND: f64 = 0.84;
/// With less depth than this for a step there are no risers.
const FOOTHOLD: f64 = 0.17;

pub(super) fn kind() -> Kind {
    Kind {
        name: "stairs",
        label: "Stairs",
        group: G,
        range: vec![
            range("rise", "Up to the next floor", 2.9, 2.0, 3.6, 0.01),
            range("wide", "Width", 0.9, 0.6, 1.4, 0.05),
            range("long", "Length on the floor", 3.2, 1.3, 5.0, 0.05),
            range("age", "Age and wear", 35.0, 0.0, 100.0, 1.0),
        ],
        choose: vec![
            Choice::new("rail", "Rail, seen from below", &["right", "left", "both", "none"]),
            Choice::new("under", "Below", &["open", "closed"]),
            Choice::new("way", "Way", &["straight", "quarter left", "quarter right"]),
            Choice::new("wood", "Wood", &WOOD),
        ],
        make: stairs,
        parts: None,
    }
}

/// What stairs are made of.
struct Mats {
    wood: [usize; 3],
    /// The tops of the treads, paler where feet have been.
    top: usize,
}
/// One flight: from the origin toward -z, its middle at x = 0.
struct Flight {
    steps: usize,
    /// Height and depth of a step.
    h: f64,
    g: f64,
    wide: f64,
    /// How deep the floor lies under its beginning: a flight from a landing.
    under: f64,
    rail: [bool; 2],
    closed: bool,
    /// How the rail is filled: slender staves or flat slats.
    slats: bool,
}
impl Flight {
    fn long(&self) -> f64 {
        self.steps as f64 * self.g
    }
    fn rise(&self) -> f64 {
        self.steps as f64 * self.h
    }
    /// The line over the edges of the treads, `t` from the beginning.
    fn line(&self, t: f64) -> f64 {
        self.h * (t / self.g + 1.0)
    }
    /// How deep a tread is: where the step is short, treads lie over one another.
    fn tread(&self) -> f64 {
        (self.g + NOSE + RISER).max(0.2)
    }
    /// The lower edge of the strings: under the back of every tread.
    fn low(&self, t: f64) -> f64 {
        (self.line(t) - self.h * (self.tread() / self.g).max(1.0) - 0.1).max(0.0)
    }
}

fn stairs(k: &mut Kit, d: &Val, r: &mut Draw) {
    let age = d.n("age") / 100.0;
    let wood = shades(k, d.s("wood"), age);
    let top = worn(k, d.s("wood"), age * 0.8);
    let m = Mats { wood, top };
    let (rise, wide, long) = (d.n("rise"), d.n("wide"), d.n("long"));
    let steps = round(rise / STEP).max(2.0);
    let h = rise / steps;
    let rail = [matches!(d.s("rail"), "left" | "both"), matches!(d.s("rail"), "right" | "both")];
    let closed = d.is("under", "closed");
    let slats = r.is(0.4);
    let flight = |steps: usize, g: f64, under: f64| Flight { steps, h, g, wide, under, rail, closed, slats };
    if !d.s("way").starts_with("quarter") {
        k.at([0.0, 0.0, long / 2.0], 0.0, |k| build(k, r, &m, &flight(steps as usize, long / steps, 0.0)));
        return;
    }
    // the landing takes the place of one tread
    let low = (steps as usize - 1) / 2;
    let high = steps as usize - 1 - low;
    let g = clamp((long - wide) / low as f64, 0.1, 0.32);
    let y = (low + 1) as f64 * h;
    let (z, across) = (low as f64 * g + wide, high as f64 * g);
    let s = if d.is("way", "quarter left") { -1.0 } else { 1.0 };
    k.at([-s * across / 2.0, 0.0, z / 2.0], 0.0, |k| {
        build(k, r, &m, &flight(low, g, 0.0));
        k.at([0.0, 0.0, -(low as f64) * g], 0.0, |k| landing(k, r, &m, &flight(low, g, 0.0), y, s));
        k.at([s * wide / 2.0, y, -(low as f64 * g + wide / 2.0)], -90.0 * s, |k| build(k, r, &m, &flight(high, g, y)));
    });
}

fn build(k: &mut Kit, r: &mut Draw, m: &Mats, f: &Flight) {
    let (long, rise, half) = (f.long(), f.rise(), f.wide / 2.0);
    let inner = half - STRING + 0.01;
    for i in 1..=f.steps {
        let n = i as f64;
        let (front, y) = ((n - 1.0) * f.g, n * f.h);
        let back = (front + f.tread()).min(long);
        let mat = *r.of(&m.wood);
        let shift = r.next() * 9.0;
        let mats = BoxMats { top: Some(m.top), ..BoxMats::default() };
        k.block("tread", mat, [0.0, y - TREAD, -(front + back) / 2.0], [inner * 2.0, TREAD, back - front], BoxOpt { shift, mats, ..BoxOpt::default() });
        if f.g >= FOOTHOLD {
            let mat = *r.of(&m.wood);
            let shift = r.next() * 9.0;
            let (y0, y1) = (y - f.h, y - TREAD);
            k.block("riser", mat, [0.0, y0, -(front + NOSE + RISER / 2.0)], [inner * 2.0, y1 - y0, RISER], BoxOpt { shift, ..BoxOpt::default() });
        }
    }
    // the strings: cut level at the floor, upright at the top
    let (over, slope) = (0.04, f.h.hypot(f.g));
    let foot = f.g * (f.h * (f.tread() / f.g).max(1.0) + 0.1 - f.h) / f.h;
    let head = f.g * ((rise - over) / f.h - 1.0);
    let ring = [[0.0, 0.0], [-foot, 0.0], [-long, f.low(long)], [-long, rise], [-head, rise], [0.0, f.h + over]];
    for s in [-1.0, 1.0] {
        let x = s * (half - STRING / 2.0);
        cut_board(k, "string", m.wood[0], &ring, x - STRING / 2.0, x + STRING / 2.0, [-f.g / slope, f.h / slope]);
    }
    if f.closed {
        boarding(k, r, m, f);
    }
    for (on, s) in f.rail.into_iter().zip([-1.0, 1.0]) {
        if on {
            rail(k, r, m, f, s * (half - POST / 2.0));
        }
    }
}

/// Upright boards under both strings and across the back, down to the floor.
fn boarding(k: &mut Kit, r: &mut Draw, m: &Mats, f: &Flight) {
    let (long, half) = (f.long(), f.wide / 2.0);
    for s in [-1.0, 1.0] {
        let x = s * (half - 0.024);
        let mut t = 0.0;
        while t < long - 1e-6 {
            let mut wide = r.within(0.14, 0.21);
            if long - t - wide < 0.09 {
                wide = long - t;
            }
            let (a, b) = (t + 0.002, t + wide - 0.002);
            t += wide;
            let mat = *r.of(&m.wood);
            // tucked behind the string
            let (ya, yb) = (f.low(a) + 0.03, f.low(b) + 0.03);
            if yb + f.under < 0.06 {
                continue;
            }
            cut_board(k, "side board", mat, &[[-a, -f.under], [-b, -f.under], [-b, yb], [-a, ya]], x - 0.009, x + 0.009, [0.0, 1.0]);
        }
    }
    back_boards(k, r, m, [-half + STRING, half - STRING], [-f.under, f.rise() - TREAD], -long + 0.009);
}
/// Upright boards side by side along x at `z`.
fn back_boards(k: &mut Kit, r: &mut Draw, m: &Mats, [x0, x1]: [f64; 2], [y0, y1]: [f64; 2], z: f64) {
    let n = round((x1 - x0) / 0.17).max(2.0);
    let wide = (x1 - x0) / n;
    for i in 0..n as usize {
        let mat = *r.of(&m.wood);
        let shift = r.next() * 9.0;
        k.block("back board", mat, [x0 + (i as f64 + 0.5) * wide, y0, z], [wide - 0.004, y1 - y0, 0.018], BoxOpt { shift, ..BoxOpt::default() });
    }
}

/// A post of the rail with a cap, from `y0` to `y1`.
fn newel(k: &mut Kit, m: &Mats, x: f64, z: f64, y0: f64, y1: f64) {
    k.block("newel", m.wood[0], [x, y0, z], [POST, y1 - y0, POST], BoxOpt::default());
    k.block("newel cap", m.wood[2], [x, y1, z], [POST + 0.024, 0.022, POST + 0.024], BoxOpt::default());
    let knob = [[0.018, 0.0], [0.034, 0.02], [0.034, 0.038], [0.016, 0.056], [0.0, 0.06]];
    k.lathe("newel knob", m.wood[0], [x, y1 + 0.02, z], &knob, LatheOpt { sides: 8, ..LatheOpt::default() });
}
/// What fills a rail: a stave or a slat from `a` up to `b`, at the place (x, z); `along` is the axis the rail runs.
fn stave(k: &mut Kit, m: &Mats, slats: bool, x: f64, z: f64, [y0, y1]: [f64; 2], along: char) {
    let size = match (slats, along) {
        (false, _) => [0.028, y1 - y0, 0.028],
        (true, 'z') => [0.018, y1 - y0, 0.062],
        (true, _) => [0.062, y1 - y0, 0.018],
    };
    k.block("stave", m.wood[1], [x, y0, z], size, BoxOpt::default());
}

/// The rail over one string.
fn rail(k: &mut Kit, r: &mut Draw, m: &Mats, f: &Flight, x: f64) {
    let long = f.long();
    let (a, b) = (POST / 2.0, long - POST / 2.0);
    newel(k, m, x, -a, 0.0, f.line(a) + HAND + 0.1);
    newel(k, m, x, -b, f.low(b).min(f.rise() - 0.1), f.line(b) + HAND + 0.1);
    k.beam("hand rail", m.wood[2], [x, f.line(a) + HAND, -a], [x, f.line(b) + HAND, -b], 0.055, 0.06, BeamOpt::default());
    let every = if f.g < 0.13 { 2 } else { 1 };
    for i in (1..=f.steps).step_by(every) {
        let t = (i as f64 - 0.5) * f.g + r.within(-0.004, 0.004);
        if t > POST + 0.03 && t < long - POST - 0.03 {
            let foot = (f.line(t) + 0.03).min(f.rise() - 0.01);
            stave(k, m, f.slats, x, -t, [foot, f.line(t) + HAND - 0.02], 'z');
        }
    }
}

/// The landing of a quarter turn, its front edge at the origin: `y` over the floor, the next flight going off to the
/// side `s` (-1 left, 1 right).
fn landing(k: &mut Kit, r: &mut Draw, m: &Mats, f: &Flight, y: f64, s: f64) {
    let (w, half) = (f.wide, f.wide / 2.0);
    let mid = -w / 2.0;
    let n = round(w / 0.17).max(3.0);
    let board = w / n;
    for i in 0..n as usize {
        let shift = r.next() * 9.0;
        let mat = *r.of(&m.wood);
        let mats = BoxMats { top: Some(m.top), ..BoxMats::default() };
        k.block("landing", mat, [0.0, y - TREAD, -(i as f64 + 0.5) * board], [w, TREAD, board - 0.004], BoxOpt { shift, mats, ..BoxOpt::default() });
    }
    // its frame on four legs; the frame's front stands where the riser would
    let (low, high) = (y - TREAD - 0.15, y - TREAD);
    let edge = half - 0.03;
    for z in [-0.03 - NOSE, -w + 0.03] {
        k.block("bearer", m.wood[0], [0.0, low, z], [w - 0.01, high - low, 0.05], BoxOpt::default());
    }
    for x in [-edge, edge] {
        k.block("bearer", m.wood[0], [x, low, mid], [0.05, high - low, w - 0.12], BoxOpt::default());
        for z in [-0.05 - NOSE, -w + 0.05] {
            k.block("leg", m.wood[0], [x - x.signum() * 0.012, 0.0, z], [0.08, low + 0.02, 0.08], BoxOpt::default());
        }
    }
    if f.closed {
        back_boards(k, r, m, [-half + 0.02, half - 0.02], [0.0, high], -w + 0.012);
        k.at([-s * (half - 0.012), 0.0, mid], 90.0, |k| back_boards(k, r, m, [-half + 0.03, half - 0.03], [0.0, high], 0.0));
    }
    // the outer rail goes on round the landing, along its side and its back
    let outer = usize::from(s < 0.0);
    if !f.rail[outer] {
        return;
    }
    let (x, back, hand) = (-s * (half - POST / 2.0), -w + POST / 2.0, y + HAND + 0.1);
    newel(k, m, x, back, y - 0.02, hand + 0.1);
    newel(k, m, x, -POST / 2.0, y - 0.02, hand + 0.1);
    newel(k, m, -x, back, y - 0.02, hand + 0.1);
    k.beam("hand rail", m.wood[2], [x, hand, -POST / 2.0], [x, hand, back], 0.055, 0.06, BeamOpt::default());
    k.beam("hand rail", m.wood[2], [x, hand, back], [-x, hand, back], 0.055, 0.06, BeamOpt::default());
    let count = round((w - 2.0 * POST) / 0.15).max(2.0);
    for i in 0..count as usize {
        let t = (i as f64 + 0.5) / count * (w - 2.0 * POST) + POST;
        stave(k, m, f.slats, x, -t, [y - 0.01, hand - 0.02], 'z');
        stave(k, m, f.slats, -half + t, back, [y - 0.01, hand - 0.02], 'x');
    }
}
