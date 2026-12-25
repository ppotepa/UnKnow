//! A bubble on the frame: where it stands by its speaker, and how it and its tail are drawn. It never leaves the world
//! and never covers who speaks.

use super::*;

/// Where on the edge of a bubble its tail goes out.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Tail {
    /// The bubble stands over the head.
    Down,
    /// Under the feet.
    Up,
    /// On the speaker's right side, as the picture shows them.
    Left,
    /// On their left side.
    Right,
}

/// A bubble placed: its box, its tail and where along that edge the tail points, the words in it (none: the dots of a
/// talk not heard).
#[derive(Clone, Debug)]
pub(super) struct Pop {
    pub(super) rect: R,
    pub(super) tail: Tail,
    pub(super) at: i32,
    pub(super) lines: Vec<String>,
}

/// Who speaks, on the frame: the point over the head, the box of the figure when the picture shows them, and what is
/// seen of them, as runs `(y, x0, x1)`.
#[derive(Clone, Debug)]
pub(super) struct Speaker {
    pub(super) head: (i32, i32),
    pub(super) body: Option<R>,
    /// What is seen of them, where it is given with them; who is found in the picture is asked for it only when a place
    /// beside them is tried (`place_seen`).
    #[cfg_attr(not(test), allow(dead_code))]
    pub(super) rows: Vec<(i32, i32, i32)>,
}

impl Speaker {
    /// Where a person is on the frame; none when they are not in the picture and nothing of theirs hangs at its edge.
    pub(super) fn of(g: &Game, who: PersonId) -> Option<Speaker> {
        Some(Speaker { head: project::mouth(g, who)?, body: project::person_box(g, who), rows: Vec::new() })
    }

    /// How far the figure goes to the left and to the right at the height of a bubble beside it.
    fn sides(&self, rows: &[(i32, i32, i32)], y: i32, h: i32) -> (i32, i32) {
        let body = self.body.unwrap_or((self.head.0, self.head.1, 1, 1));
        let band = rows.iter().filter(|r| (y - 2..y + h + 2).contains(&r.0));
        let seen = band.map(|r| (r.1, r.2)).reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))).unwrap_or((body.0, body.0 + body.2));
        // a tool held up beside the head is not the head
        (seen.0.min(self.head.0 - HALF_HEAD), seen.1.max(self.head.0 + HALF_HEAD))
    }
}

/// Half the width of a head, in pixels.
const HALF_HEAD: i32 = 6;

/// The size of the box of the dots.
const DOTS: (i32, i32) = (34, 18);

/// True when two boxes come within two pixels of one another.
pub(super) fn near(a: R, b: R) -> bool {
    a.0 < b.0 + b.2 + 2 && b.0 < a.0 + a.2 + 2 && a.1 < b.1 + b.3 + 2 && b.1 < a.1 + a.3 + 2
}

/// Places a bubble for a speaker inside `v`: over the head if it can, centred or shifted to either side; else beside the
/// head; else under the feet. The first place is taken that covers neither another bubble (`taken`) nor anybody
/// (`people`); else the first that covers no bubble; else the first that does not cover the speaker.
#[cfg(test)]
pub(super) fn place(c: &Canvas, v: pane::Rect, who: &Speaker, lines: Vec<String>, taken: &[R], people: &[R]) -> Pop {
    place_seen(c, v, who, || who.rows.clone(), lines, taken, people)
}

/// The same, with what is seen of the speaker found by `rows` when it is first needed.
pub(super) fn place_seen(c: &Canvas, v: pane::Rect, who: &Speaker, rows: impl Fn() -> Vec<(i32, i32, i32)>, lines: Vec<String>, taken: &[R], people: &[R]) -> Pop {
    let seen = std::cell::OnceCell::new();
    let widest = lines.iter().map(|l| c.text_width(l, 1)).max().unwrap_or(0);
    let (w, h) = if lines.is_empty() { DOTS } else { ((widest + 12).max(24), lines.len() as i32 * 10 + 8) };
    let ((x, y), body) = (who.head, who.body.unwrap_or((who.head.0, who.head.1, 1, 1)));
    let inside_x = |x: i32| x.clamp(v.x + 2, (v.x + v.w - w - 2).max(v.x + 2));
    let inside_y = |y: i32| y.clamp(v.y + 2, (v.y + v.h - h - 2).max(v.y + 2));
    let over = y - h - TAIL + 1;
    let under = (body.1 + body.3).max(y) + TAIL;
    let across = [x - w / 2, x - w + 14, x - 14];
    // where the bubble would stand if the world went on, and its tail
    let spots = across.map(|bx| (bx, over, Tail::Down)).into_iter();
    let spots = spots.chain([0, h / 2, h - 10].into_iter().flat_map(|up| {
        let by = inside_y(y + 4 - up);
        let (left, right) = who.sides(seen.get_or_init(&rows), by, h);
        [(right + 1 + TAIL, by, Tail::Left), (left - TAIL - w, by, Tail::Right)]
    }));
    let spots = spots.chain(across.map(|bx| (bx, under, Tail::Up)));
    let pops = spots.filter_map(|(bx, by, tail)| {
        let (rx, ry) = (inside_x(bx), inside_y(by));
        // pushed back into the world along its tail it would lie over the speaker
        let fits = match tail {
            Tail::Down | Tail::Up => ry == by,
            Tail::Left | Tail::Right => rx == bx,
        };
        let at = match tail {
            Tail::Down | Tail::Up => x.clamp(rx + 8, rx + w - 9),
            Tail::Left | Tail::Right => (y + 6).clamp(ry + 8, ry + h - 9),
        };
        fits.then(|| Pop { rect: (rx, ry, w, h), tail, at, lines: Vec::new() })
    });
    let clear = |p: &Pop, of: &[R]| !of.iter().any(|&a| near(a, p.rect));
    // The places are tried one by one, so that those after the one taken are not worked out.
    let (mut free, mut first, mut best) = (None, None, None);
    for p in pops {
        if clear(&p, taken) {
            if clear(&p, people) {
                best = Some(p);
                break;
            }
            free.get_or_insert_with(|| p.clone());
        }
        first.get_or_insert(p);
    }
    // Nobody leaves room for it only when the speaker fills the world: then it stands at the top.
    let top = || Pop { rect: (inside_x(x - w / 2), inside_y(v.y), w, h), tail: Tail::Down, at: x.clamp(v.x + 10, v.x + v.w - 11), lines: Vec::new() };
    let pop = best.or(free).or(first).unwrap_or_else(top);
    Pop { lines, ..pop }
}

impl Pop {
    /// The same bubble moved by so much, as a scratch of its own size needs it.
    pub(super) fn moved(&self, (dx, dy): (i32, i32)) -> Pop {
        let (x, y, w, h) = self.rect;
        let at = self.at + match self.tail {
            Tail::Down | Tail::Up => dx,
            Tail::Left | Tail::Right => dy,
        };
        Pop { rect: (x + dx, y + dy, w, h), tail: self.tail, at, lines: self.lines.clone() }
    }
}

/// The tail of a bubble, `reach` pixels long: a wedge of the face with a dark edge.
fn wedge(c: &mut Canvas, pop: &Pop, reach: i32, face: u8, whole: bool) {
    let (bx, by, w, h) = pop.rect;
    for i in 0..=reach {
        let half = reach - i;
        for k in -half..=half {
            let edge = k.abs() == half;
            if edge && !whole && half > 0 && i == 0 {
                continue;
            }
            let (x, y) = match pop.tail {
                Tail::Down => (pop.at + k, by + h - 1 + i),
                Tail::Up => (pop.at + k, by - i),
                Tail::Left => (bx - i, pop.at + k),
                Tail::Right => (bx + w - 1 + i, pop.at + k),
            };
            c.pixel(x, y, if edge { pal::INK } else { face });
        }
    }
}

/// Draws a placed bubble: a plain one with an ink border, a whisper dotted on a shaded face.
pub(super) fn draw_pop(c: &mut Canvas, pop: &Pop, whisper: bool) {
    let (bx, by, w, h) = pop.rect;
    let face = if whisper { pal::SHADE } else { pal::PAPER };
    c.fill(bx, by, w, h, if whisper { face } else { pal::INK });
    if whisper {
        for i in (0..w).step_by(2) {
            c.fill(bx + i, by, 1, 1, pal::INK);
            c.fill(bx + i, by + h - 1, 1, 1, pal::INK);
        }
        for j in (0..h).step_by(2) {
            c.fill(bx, by + j, 1, 1, pal::INK);
            c.fill(bx + w - 1, by + j, 1, 1, pal::INK);
        }
    } else {
        c.fill(bx + 1, by + 1, w - 2, h - 2, face);
    }
    wedge(c, pop, if whisper { 3 } else { TAIL }, face, !whisper);
    for (i, line) in pop.lines.iter().enumerate() {
        c.text(bx + 6, by + 4 + i as i32 * 10, line, pal::INK, 1);
    }
}

/// Draws a bubble with three dots, one of them lifting in turn every `beat` frames: a reply that is due, or, dimmed, a
/// talk that is seen and not heard.
pub(super) fn draw_dots(c: &mut Canvas, pop: &Pop, dimmed: bool, beat: u64, age: u64) {
    let (bx, by, w, h) = pop.rect;
    let (face, dot) = if dimmed { (pal::SHADE, pal::PAPER) } else { (pal::PAPER, pal::INK) };
    c.fill(bx, by, w, h, pal::INK);
    c.fill(bx + 1, by + 1, w - 2, h - 2, face);
    wedge(c, pop, 4, face, true);
    let lift = (age / beat % 3) as i32;
    for k in 0..3 {
        let up = if k == lift { 3 } else { 0 };
        c.fill(bx + 7 + k * 9, by + 9 - up, 4, 4, dot);
    }
}
