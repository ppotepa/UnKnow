use super::*;

/// The position of a role in `Role::ALL`, by an exhaustive match: a role added to the enum
/// fails to compile here until it is also listed in `ALL` and given its own definition.
fn slot(r: Role) -> usize {
    match r {
        Role::Title => 0,
        Role::Heading => 1,
        Role::Body => 2,
    }
}

#[test]
fn every_role_has_one_definition() {
    assert_eq!(Role::ALL.len(), 3);
    for (i, r) in Role::ALL.iter().enumerate() {
        assert_eq!(slot(*r), i, "{r:?} is listed out of order or twice");
    }
    let names: Vec<&str> = Role::ALL.iter().map(|r| r.spec().name).collect();
    let mut unique = names.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), names.len(), "two roles share a name: {names:?}");
    for r in Role::ALL {
        let s = r.spec();
        assert!(s.scale >= 1 && s.scale <= 3, "{}: scale {}", s.name, s.scale);
        assert!(s.line >= 8 * s.scale, "{}: a line of {} is shorter than its glyphs", s.name, s.line);
        assert!(s.tracking >= 0, "{}: negative letter spacing", s.name);
    }
    // The body role is the font's line height, and the heading is the body set bold.
    assert_eq!(Font::proportional().line, Role::Body.spec().line);
    assert_eq!(Role::text(true), Role::Heading);
    assert_eq!(Role::text(false), Role::Body);
    let body = Role::Body.spec();
    let heading = Role::Heading.spec();
    assert_eq!((body.scale, body.tracking), (heading.scale, heading.tracking));
}

#[test]
fn the_roles_draw_the_pixels_the_scale_calls_drew() {
    let f = Font::proportional();
    let s = "Hello, Zażółć (1-2)";
    let draw = |role: Option<Role>, scale: i32, bold: bool| {
        let mut b = Buffer::new(400, 40);
        let mut p = Painter::new(&mut b);
        let end = match role {
            Some(r) => f.draw_as(&mut p, 4, 12, s, 1, r),
            None => f.draw(&mut p, 4, 12, s, 1, scale, bold),
        };
        (b.px, end)
    };
    assert_eq!(draw(Some(Role::Body), 0, false), draw(None, 1, false));
    assert_eq!(draw(Some(Role::Heading), 0, false), draw(None, 1, true));
    assert_eq!(f.measure_as("Hello", Role::Body), f.measure("Hello", 1));
    assert_eq!(f.measure_as("Hello", Role::Heading), f.measure("Hello", 1) + 5);
    // The title is the body's glyphs at twice the size, with the title's own line.
    assert_eq!(f.measure_as("Hello", Role::Title), f.measure("Hello", 2));
    assert!(Role::Title.spec().line > Role::Body.spec().line);
}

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

#[test]
fn frame_surface_clips_at_the_frames_edges() {
    let mut fr = platform::Frame::new(700, 390);
    fr.pixels.fill(0);
    let (w, h) = (700, 390);
    let mut s = FrameSurface::new(&mut fr);
    let mut p = Painter::new(&mut s);
    assert_eq!(p.bounds(), Rect::new(0, 0, w, h));
    p.fill(Rect::new(-5, -5, 10, 10), 9);
    p.fill(Rect::new(w - 5, h - 5, 10, 10), 9);
    let n = fr.pixels.iter().filter(|&&c| c == 9).count();
    assert_eq!(n, 50);
    assert_eq!(fr.pixels[0], 9);
    assert_eq!(fr.pixels[fr.pixels.len() - 1], 9);
    assert_eq!(fr.pixels[5], 0);
}

#[test]
fn no_forbidden_constructs_in_src() {
    // Every production source of the crate, test code dropped wherever it sits; the rules are in `source_rules`.
    assert_eq!(crate::source_rules::check_sources(&crate::source_rules::SOURCES), Vec::<String>::new());
}

/// Paints one button of a style into a fresh 60x20 buffer, with the pointer at `at`.
fn paint_button(style: ButtonStyle, at: (i32, i32)) -> (Vec<u8>, bool) {
    let th = theme();
    let font = Font::proportional();
    let mut buf = Buffer::new(60, 20);
    buf.px.fill(255);
    let hit = {
        let mut p = Painter::new(&mut buf);
        let pointer = Pointer { x: at.0, y: at.1, ..Default::default() };
        let mut ui = Ui { p: &mut p, theme: &th, font: &font, pointer, hot: true, nav: &[], area: Rect::default(), tips: Vec::new() };
        ui.button_styled(Rect::new(5, 4, 50, 12), "Buy", style)
    };
    (buf.px.to_vec(), hit)
}

#[test]
fn a_primary_button_is_filled_with_the_accent_and_a_quiet_one_is_flat() {
    let th = theme();
    let away = (-1, -1);
    let (primary, _) = paint_button(ButtonStyle::Primary, away);
    let (quiet, _) = paint_button(ButtonStyle::Quiet, away);
    let (plain, _) = paint_button(ButtonStyle::Plain, away);
    let count = |b: &[u8], c: u8| b.iter().filter(|&&x| x == c).count();
    assert!(count(&primary, th.accent) > 200, "the accent fills the button");
    assert_eq!(count(&plain, th.accent), 0);
    assert_eq!(count(&quiet, th.accent), 0);
    // Quiet at rest draws only its faint text: no frame pixel.
    assert_eq!(count(&quiet, th.frame), 0);
    assert!(count(&quiet, th.faint) > 0);
    assert!(count(&primary, th.on_accent) > 0, "the label is in on_accent");
    assert_ne!(primary, plain);
}

#[test]
fn a_quiet_button_shows_its_frame_only_on_hover_and_plain_equals_the_old_button() {
    let th = theme();
    let (rest, _) = paint_button(ButtonStyle::Quiet, (-1, -1));
    let (hover, _) = paint_button(ButtonStyle::Quiet, (20, 8));
    assert!(hover.iter().filter(|&&x| x == th.frame).count() > 0);
    assert_ne!(rest, hover);
    // `button` is `button_styled(.., Plain)`.
    let font = Font::proportional();
    let mut buf = Buffer::new(60, 20);
    buf.px.fill(255);
    {
        let mut p = Painter::new(&mut buf);
        let mut ui = Ui { p: &mut p, theme: &th, font: &font, pointer: Pointer { x: -1, y: -1, ..Default::default() }, hot: true, nav: &[], area: Rect::default(), tips: Vec::new() };
        ui.button(Rect::new(5, 4, 50, 12), "Buy");
    }
    assert_eq!(buf.px.to_vec(), paint_button(ButtonStyle::Plain, (-1, -1)).0);
}

#[test]
fn a_styled_button_is_clicked_on_its_border_pixels_and_not_outside() {
    for style in [ButtonStyle::Primary, ButtonStyle::Quiet] {
        let th = theme();
        let font = Font::proportional();
        let hit = |x: i32, y: i32| {
            let mut buf = Buffer::new(60, 20);
            let mut p = Painter::new(&mut buf);
            let pointer = Pointer { x, y, released: true, ..Default::default() };
            let mut ui = Ui { p: &mut p, theme: &th, font: &font, pointer, hot: true, nav: &[], area: Rect::default(), tips: Vec::new() };
            ui.button_styled(Rect::new(5, 4, 50, 12), "Buy", style)
        };
        assert!(hit(5, 4) && hit(54, 15), "{style:?}: the corners of the rectangle click");
        assert!(!hit(4, 4) && !hit(55, 15) && !hit(30, 16), "{style:?}: outside does not");
    }
}
