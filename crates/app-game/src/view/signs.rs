//! The signs over people's heads: how a sign grows and fades, which one an expression shows, and how it is drawn.

use super::*;
use project::Box4;

/// Frames a sign takes to grow, and to go.
pub(super) const POP: u64 = 10;
pub(super) const GONE: u64 = 8;

/// Size of a sign in eighths of full, `t` frames after it began: it grows past full, settles,
/// then pulses gently between 8 and 9.
pub(crate) fn sign_size(t: u64, phase: u64) -> i32 {
    if t < POP {
        return [2, 4, 6, 9, 8][(t / 2) as usize];
    }
    8 + ((t + phase) / 24 % 2) as i32
}

/// Size of a sign `t` frames after it began to go: it shrinks away.
pub(crate) fn sign_fade(t: u64) -> i32 {
    [7, 6, 4, 3, 2, 1, 1, 0][t.min(GONE - 1) as usize]
}

/// What a person's sign did last: its kind (0 for none), when it began, and the kind
/// that is going and since when.
#[derive(Clone, Copy)]
pub(super) struct Shown {
    kind: u8,
    since: i64,
    out: Option<(u8, u64)>,
    seen: u64,
    /// Where the sign was laid last (`choose`); none when it was left out or not laid yet.
    place: Option<u8>,
}

thread_local! {
    /// One small timer per person, kept by the drawing alone: the game does not know of it.
    static SIGNS: RefCell<Vec<Option<Shown>>> = const { RefCell::new(Vec::new()) };
}

/// Follows a person's sign by the frame counter. Returns the kind to draw and its size in
/// eighths, or none. A sign that is already there when first seen counts as old.
pub(super) fn track(who: u32, want: u8, age: u64) -> Option<(u8, i32)> {
    SIGNS.with(|all| {
        let mut all = all.borrow_mut();
        if all.len() <= who as usize {
            all.resize(who as usize + 1, None);
        }
        let fresh = Shown { kind: want, since: age as i64 - 1000, out: None, seen: age, place: None };
        let e = all[who as usize].filter(|e| e.seen <= age).unwrap_or(fresh);
        let mut e = Shown { seen: age, ..e };
        if want != e.kind {
            e.out = (e.kind != 0).then_some((e.kind, age));
            e.kind = want;
            e.since = age as i64 + if e.out.is_some() { GONE as i64 } else { 0 };
        }
        let mut shown = None;
        if let Some((k, at)) = e.out {
            if age - at < GONE {
                shown = Some((k, sign_fade(age - at)));
            } else {
                e.out = None;
            }
        }
        if shown.is_none() && e.kind != 0 && age as i64 >= e.since {
            shown = Some((e.kind, sign_size((age as i64 - e.since) as u64, who as u64 * 9)));
        }
        all[who as usize] = Some(e);
        shown
    })
}

/// The sign for a kind: 1 to 4 are the moods, 5 an overheard word.
pub(super) fn sign_rows(kind: u8) -> (Option<&'static [u8; 8]>, u8) {
    let mood = |e| (mark(e), pal::INK);
    match kind {
        1 => mood(Expression::Content),
        2 => mood(Expression::Worried),
        3 => mood(Expression::Angry),
        4 => mood(Expression::Wary),
        _ => (Some(&EAR), pal::ACCENT),
    }
}

pub(super) fn kind_of(expression: Expression, heard: bool) -> u8 {
    match (heard, expression) {
        (true, _) => 5,
        (_, Expression::Content) => 1,
        (_, Expression::Worried) => 2,
        (_, Expression::Angry) => 3,
        (_, Expression::Wary) => 4,
        (_, Expression::Neutral) => 0,
    }
}

/// Draws a sign over a head: a box standing on `bottom`, centred on `cx`, `eighths` of full size.
/// While small it is an empty box; the sign shows once it is nearly full.
#[allow(clippy::too_many_arguments)]
pub(crate) fn sign_box(c: &mut Canvas, cx: i32, bottom: i32, u: i32, rows: &[u8; 8], ink: u8, edge: u8, eighths: i32) {
    let side = (8 * u + (2 * u).max(4)) * eighths / 8;
    if side < 3 {
        return;
    }
    let (left, top) = (cx - side / 2, bottom - side);
    c.fill(left, top, side, side, pal::PAPER);
    for k in 0..(u / 2).max(1) {
        c.outline(left + k, top + k, side - 2 * k, side - 2 * k, edge);
    }
    if eighths >= 7 {
        let off = (side - 8 * u) / 2;
        c.pattern(left + off, top + off, &rows[..], 8, u as u32, ink);
    }
}

/// The side of a sign of unit `u`, in pixels, at its largest.
fn side(u: i32) -> i32 {
    9 * (8 * u + (2 * u).max(4)) / 8
}

/// True when two boxes of the frame have a pixel in common.
fn meet(a: Box4, b: Box4) -> bool {
    a.0 < b.0 + b.2 && b.0 < a.0 + a.2 && a.1 < b.1 + b.3 && b.1 < a.1 + a.3
}

/// Where the sign over a head goes. `head` is the middle and the lowest row of the sign over it, `others` are the heads
/// of the other people, `laid` the signs laid before, `sizes` the side of a full sign and of a half one. The places are
/// numbered: over the head, half a sign to the left, to the right, then the same three at half size. The first that
/// meets no other head and no sign is taken, but the one of `last` is kept while it is free. None: no sign.
pub(super) fn choose(head: (i32, i32), others: &[Box4], laid: &[Box4], sizes: [i32; 2], last: Option<u8>) -> Option<(u8, Box4)> {
    let at = |n: u8| {
        let side = sizes[usize::from(n / 3)];
        let shift = [0, -side / 2, side / 2][usize::from(n % 3)];
        (head.0 + shift - side / 2, head.1 - side, side, side)
    };
    let free = |b: Box4| !others.iter().chain(laid).any(|&o| meet(b, o));
    last.into_iter().chain(0..6).map(|n| (n, at(n))).find(|&(_, b)| free(b))
}

/// A sign as laid on the frame: whose, its middle and lowest row, the size of a point of its rows, what it shows, and
/// how large it is now in eighths of full.
#[derive(Clone, Copy)]
pub(super) struct Laid {
    pub(super) who: PersonId,
    pub(super) x: i32,
    pub(super) bottom: i32,
    pub(super) u: i32,
    rows: &'static [u8; 8],
    ink: u8,
    eighths: i32,
}

/// The box of the head of a person on the frame: the upper sixth of their box, at least 12 pixels wide.
fn head_box(g: &Game, who: PersonId) -> Option<Box4> {
    let (x, y, w, h) = project::person_box(g, who)?;
    let wide = w.max(12);
    Some((x + w / 2 - wide / 2, y, wide, (h / 6).max(1)))
}

/// Lays out the signs of who is with the player, from the nearest to the farthest, clear of each other and of everybody
/// else's head. Who is hidden behind something has none.
pub(super) fn laid(g: &Game) -> Vec<Laid> {
    let u = (project::tile_px(g) / 16).max(1);
    let with: Vec<PersonId> = (0..g.sim.bodies().len() as u32).map(PersonId).filter(|&p| g.with_player(p)).collect();
    let heads: Vec<(PersonId, Box4)> = with
        .iter()
        .copied()
        .chain((!with.contains(&g.player)).then_some(g.player))
        .filter(|&p| p == g.player || (project::may_show(g, p) && !project::hidden(g, p)))
        .filter_map(|p| Some((p, head_box(g, p)?)))
        .collect();
    let mut people: Vec<PersonId> = with.into_iter().filter(|&p| p != g.player).collect();
    people.sort_by_key(|&p| (std::cmp::Reverse(g.feet(p).1), p.0));
    let mut out: Vec<Laid> = Vec::new();
    let mut taken: Vec<Box4> = Vec::new();
    for who in people {
        let heard = g.marks.iter().any(|m| m.0 == who);
        let Some((kind, eighths)) = track(who.0, kind_of(g.sim.tension(who).expression(), heard), g.anim) else { continue };
        let ((Some(rows), ink), Some(head)) = (sign_rows(kind), project::head(g, who)) else { continue };
        if project::hidden(g, who) {
            continue;
        }
        let others: Vec<Box4> = heads.iter().filter(|h| h.0 != who).map(|h| h.1).collect();
        let half = (u / 2).max(1);
        let last = SIGNS.with_borrow(|all| all.get(who.0 as usize).copied().flatten().and_then(|e| e.place));
        let chosen = choose(head, &others, &taken, [side(u), side(half)], last);
        SIGNS.with_borrow_mut(|all| {
            if let Some(Some(e)) = all.get_mut(who.0 as usize) {
                e.place = chosen.map(|c| c.0);
            }
        });
        let Some((n, b)) = chosen else { continue };
        taken.push(b);
        out.push(Laid { who, x: b.0 + b.2 / 2, bottom: head.1, u: if n < 3 { u } else { half }, rows, ink, eighths });
    }
    out
}

/// What a layout was made for: the game, its frame and its turn.
type Of = (usize, u64, u64);

thread_local! {
    /// The signs of the frame at hand, kept by the drawing alone.
    static LAID: RefCell<Option<(Of, Vec<Laid>)>> = const { RefCell::new(None) };
}

fn of(g: &Game) -> Of {
    (std::ptr::from_ref(g) as usize, g.anim, g.age)
}

/// How much of the frame the sign over a person's head takes, upwards from the head; nothing when they have none, or
/// when theirs stands aside and does not lie over the head.
pub(crate) fn sign_height(g: &Game, who: PersonId) -> i32 {
    let u = (project::tile_px(g) / 16).max(1);
    if LAID.with_borrow(|l| l.as_ref().is_none_or(|l| l.0 != of(g))) {
        let made = laid(g);
        LAID.set(Some((of(g), made)));
    }
    let found = LAID.with_borrow(|l| l.as_ref().and_then(|l| l.1.iter().find(|s| s.who == who).copied()));
    let Some(s) = found else { return 0 };
    let Some((x, _)) = project::head(g, who) else { return 0 };
    // the marks laid over a sign are eight points wide, over the middle of the head
    let over = (s.x - x).abs() < side(s.u) / 2 + 4 * u;
    if over { side(s.u) } else { 0 }
}

/// The signs over the heads of who is with the player, as laid out for this frame.
pub(super) fn draw(c: &mut Canvas, g: &Game) {
    let v = g.screen.world;
    let c = &mut c.part(0, 0, v.x + v.w, v.y + v.h);
    let made = laid(g);
    for s in &made {
        sign_box(c, s.x, s.bottom, s.u, s.rows, s.ink, pal::INK, s.eighths);
    }
    LAID.set(Some((of(g), made)));
}

#[cfg(test)]
mod tests;
