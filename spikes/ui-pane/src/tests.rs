use super::*;

#[test]
fn proportional_font_is_narrower_and_wraps_by_pixels() {
    let f = Font::proportional();
    let fixed = Font::fixed();
    let s = "a middle-aged grey-haired stranger in yellow";
    assert!(f.measure(s, 1) < fixed.measure(s, 1));
    for l in f.wrap(s, 96, 1) {
        assert!(f.measure(&l, 1) <= 96 || !l.contains(' '));
    }
}

#[test]
fn the_same_seed_gives_the_same_theme_and_another_may_differ() {
    let c = present::palette::PALETTES[0].colors;
    let a = Theme::generate(7, &c);
    let b = Theme::generate(7, &c);
    assert_eq!((a.frame, a.corner, a.drop), (b.frame, b.corner, b.drop));
    assert_eq!(icon(1, "Self"), icon(1, "Self"));
}

#[test]
fn rect_cuts_add_up() {
    let mut r = Rect::new(0, 0, 100, 50);
    let a = r.take_top(10);
    let b = r.take_left(30);
    assert_eq!((a.h + r.h, b.w + r.w), (50, 100));
}

fn theme() -> Theme {
    Theme::generate(1, &present::palette::PALETTES[0].colors)
}

#[test]
fn list_scroll_rests_on_whole_rows() {
    let th = theme();
    let font = Font::proportional();
    let mut buf = Buffer::new(200, 200);
    let mut st = ListState::default();
    let hs = [18; 9];
    for _ in 0..12 {
        let mut p = Painter::new(&mut buf);
        let nav = [Nav::Down];
        let mut ui = Ui { p: &mut p, theme: &th, font: &font, pointer: Pointer { x: -1, y: -1, ..Default::default() }, hot: true, nav: &nav, area: Rect::default(), tips: Vec::new() };
        let r = Rect::new(0, 0, 150, 100);
        ui.list(r, &mut st, &hs, &mut |_, _, _, _| {});
        assert_eq!(st.scroll % 18, 0);
        let top = st.cursor as i32 * 18;
        assert!(top >= st.scroll && top + 18 <= st.scroll + r.h);
    }
    assert_eq!(st.cursor, 8);
}

#[test]
fn open_in_keeps_a_window_inside() {
    let mut d = Desk::default();
    let b = Rect::new(0, 0, 640, 480);
    d.open_in(1, Rect::new(500, 450, 280, 96), b);
    let r = d.rect(1);
    assert!(r.x >= 0 && r.y >= 0 && r.x + r.w <= 640 && r.y + r.h <= 480);
}

#[test]
fn rounded_masks_are_symmetric() {
    for k in 0..=4 {
        let mut buf = Buffer::new(30, 20);
        buf.px.fill(0);
        {
            let mut p = Painter::new(&mut buf);
            round_fill(&mut p, Rect::new(3, 2, 20, 14), k, 1);
        }
        for y in 0..20 {
            for x in 0..30 {
                let (mx, my) = (25 - x, 17 - y);
                if (0..30).contains(&mx) && (0..20).contains(&my) {
                    assert_eq!(buf.px[(y * 30 + x) as usize], buf.px[(y * 30 + mx) as usize]);
                    assert_eq!(buf.px[(y * 30 + x) as usize], buf.px[(my * 30 + x) as usize]);
                }
            }
        }
    }
}

#[test]
fn key_cap_returns_the_width_it_drew() {
    let th = theme();
    let font = Font::proportional();
    let mut buf = Buffer::new(80, 20);
    buf.px.fill(255);
    let w = {
        let mut p = Painter::new(&mut buf);
        let mut ui = Ui { p: &mut p, theme: &th, font: &font, pointer: Pointer::default(), hot: true, nav: &[], area: Rect::default(), tips: Vec::new() };
        ui.key_cap(10, 3, "WASD")
    };
    let col = |x: i32| (0..20).any(|y| buf.px[(y * 80 + x) as usize] != 255);
    assert!(col(10) && col(10 + w - 1));
    assert!(!col(9) && !col(10 + w));
}

#[test]
fn tabs_never_draw_outside_a_narrow_row() {
    let th = theme();
    let font = Font::proportional();
    let labels = ["Self", "Things", "Requests", "Journal", "People"];
    for start in 0..5 {
        let mut buf = Buffer::new(200, 40);
        buf.px.fill(255);
        let mut sel = start;
        {
            let mut p = Painter::new(&mut buf);
            let mut ui = Ui { p: &mut p, theme: &th, font: &font, pointer: Pointer { x: -1, y: -1, ..Default::default() }, hot: true, nav: &[], area: Rect::default(), tips: Vec::new() };
            ui.tabs(Rect::new(20, 5, 120, 18), &labels, &mut sel);
        }
        assert_eq!(sel, start);
        for y in 0..40 {
            for x in 0..200 {
                if buf.px[(y * 200 + x) as usize] != 255 {
                    assert!((20..140).contains(&x) && (5..23).contains(&y), "pixel at {x},{y}");
                }
            }
        }
        // The selected tab's accent stripe is drawn whole.
        let accent = (20..140).filter(|&x| buf.px[(6 * 200 + x) as usize] == th.accent).count();
        assert!(accent as i32 >= font.measure(labels[start], 1) + 10);
    }
}
