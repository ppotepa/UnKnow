//! The cursor of the line editor never stands inside a cluster (U02). A character put in or text taken out can join the
//! clusters round the cursor, and the cursor then goes to the right boundary, as the drawn line takes it.
//! Written by reading the source; not compiled or run.

use super::*;

const FAMILY_PAIR: &str = "👨👩";

fn typed(e: &mut Editor, s: &str) {
    for c in s.chars() {
        e.insert(c);
    }
}

/// The invariant after every step.
fn on_a_boundary(e: &Editor) {
    assert!(boundaries(e.text()).contains(&e.cursor()), "cursor {} is inside a cluster of {:?}", e.cursor(), e.text());
}

#[test]
fn a_joiner_put_between_two_emoji_leaves_the_cursor_outside_the_new_cluster_and_backspace_takes_all() {
    let mut e = Editor::default();
    typed(&mut e, FAMILY_PAIR);
    e.left();
    assert_eq!(e.cursor(), "👨".len());
    assert!(e.insert('\u{200D}'));
    on_a_boundary(&e);
    assert_eq!(e.text(), "👨\u{200D}👩");
    // the cursor is on the right boundary, the end of the one cluster
    assert_eq!(e.cursor(), e.text().len());
    e.backspace();
    assert_eq!(e.text(), "", "the whole cluster goes, not a piece of it");
}

#[test]
fn deleting_the_separator_between_regional_indicators_makes_one_flag_with_the_cursor_after_it() {
    let mut e = Editor::default();
    typed(&mut e, "🇵x🇱");
    e.home();
    e.right();
    e.delete();
    assert_eq!(e.text(), "🇵🇱");
    on_a_boundary(&e);
    assert_eq!(e.cursor(), e.text().len());
    // and by backspace from after the separator
    let mut e = Editor::default();
    typed(&mut e, "🇵x🇱");
    e.left();
    e.backspace();
    assert_eq!(e.text(), "🇵🇱");
    on_a_boundary(&e);
    e.backspace();
    assert_eq!(e.text(), "");
}

#[test]
fn an_accent_put_after_a_letter_in_the_middle_is_one_cluster_with_it() {
    let mut e = Editor::default();
    typed(&mut e, "ab");
    e.left();
    assert!(e.insert('\u{301}'));
    on_a_boundary(&e);
    assert_eq!(e.text(), "a\u{301}b");
    e.backspace();
    assert_eq!(e.text(), "b", "the letter and its accent go together");
}

#[test]
fn a_joiner_before_an_emoji_in_the_middle_of_the_text_binds_it_and_the_cursor_leaves_the_cluster() {
    let mut e = Editor::default();
    typed(&mut e, "a👍🏽b");
    e.left();
    e.left();
    assert_eq!(e.cursor(), 1);
    e.insert('\u{200D}');
    on_a_boundary(&e);
    assert_eq!(e.cursor(), "a\u{200D}👍🏽".len());
    e.backspace();
    assert_eq!(e.text(), "b");
    assert_eq!(e.cursor(), 0);
}

#[test]
fn a_paste_that_joins_clusters_keeps_the_cursor_on_a_boundary_and_the_limit_of_characters() {
    let mut e = Editor::default();
    typed(&mut e, FAMILY_PAIR);
    e.left();
    assert_eq!(e.paste("\u{200D}"), 1);
    on_a_boundary(&e);
    assert_eq!(e.text(), "👨\u{200D}👩");
    // at the limit: a pasted joiner and its follower are one cluster that does not fit; the joiner alone does
    let mut e = Editor::default();
    e.paste(&"a".repeat(MAX_CHARS - 3));
    typed(&mut e, FAMILY_PAIR);
    assert_eq!(e.text().chars().count(), MAX_CHARS - 1);
    e.left();
    assert_eq!(e.paste("\u{200D}x"), 0);
    assert_eq!(e.text().chars().count(), MAX_CHARS - 1);
    assert_eq!(e.paste("\u{200D}"), 1);
    assert_eq!(e.text().chars().count(), MAX_CHARS);
    on_a_boundary(&e);
    // and no more goes in
    assert!(!e.insert('z'));
    assert_eq!(e.paste("z"), 0);
}

#[test]
fn every_short_run_of_edits_leaves_the_cursor_on_a_cluster_boundary() {
    #[derive(Clone, Copy)]
    enum Op {
        Put(char),
        Left,
        Right,
        Back,
        Del,
        Paste(&'static str),
    }
    const OPS: [Op; 14] = [
        Op::Put('a'), Op::Put('👨'), Op::Put('👩'), Op::Put('\u{200D}'), Op::Put('🇵'), Op::Put('🇱'), Op::Put('\u{301}'),
        Op::Put('x'), Op::Left, Op::Right, Op::Back, Op::Del, Op::Paste("\u{200D}"), Op::Paste("🇱"),
    ];
    fn run(e: &Editor, depth: u32, seen: &mut usize) {
        if depth == 0 {
            return;
        }
        for op in OPS {
            let mut next = e.clone();
            match op {
                Op::Put(c) => {
                    next.insert(c);
                }
                Op::Left => next.left(),
                Op::Right => next.right(),
                Op::Back => next.backspace(),
                Op::Del => next.delete(),
                Op::Paste(s) => {
                    next.paste(s);
                }
            }
            on_a_boundary(&next);
            assert!(next.text().chars().count() <= MAX_CHARS);
            *seen += 1;
            run(&next, depth - 1, seen);
        }
    }
    let mut seen = 0;
    run(&Editor::default(), 4, &mut seen);
    assert!(seen > 10_000, "{seen}");
}
