//! The signs over people's heads: how a sign grows and fades, which one an expression shows, and how it is drawn.

use super::*;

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
        let fresh = Shown { kind: want, since: age as i64 - 1000, out: None, seen: age };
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

/// How much of the frame the sign over a person's head takes, upwards from the head; nothing when they have none.
pub(crate) fn sign_height(g: &Game, who: PersonId) -> i32 {
    let u = (project::tile_px(g) / 16).max(1);
    let has = who != g.player && g.with_player(who) && !project::hidden(g, who) && kind_of(g.sim.tension(who).expression(), g.marks.iter().any(|m| m.0 == who)) != 0;
    if has { 9 * (8 * u + (2 * u).max(4)) / 8 } else { 0 }
}

/// The signs over the heads of who is with the player, but for who is hidden behind something.
pub(super) fn draw(c: &mut Canvas, g: &Game) {
    let (t, v) = (project::tile_px(g), g.screen.world);
    let c = &mut c.part(0, 0, v.x + v.w, v.y + v.h);
    let mut people: Vec<PersonId> = (0..g.sim.bodies().len() as u32).map(PersonId).filter(|&p| p != g.player && g.with_player(p)).collect();
    people.sort_by_key(|&p| (g.feet(p).1, p.0));
    for who in people {
        let heard = g.marks.iter().any(|m| m.0 == who);
        let Some((kind, eighths)) = track(who.0, kind_of(g.sim.tension(who).expression(), heard), g.anim) else { continue };
        let ((Some(rows), ink), Some((x, y))) = (sign_rows(kind), project::head(g, who)) else { continue };
        if !project::hidden(g, who) {
            sign_box(c, x, y, (t / 16).max(1), rows, ink, pal::INK, eighths);
        }
    }
}
