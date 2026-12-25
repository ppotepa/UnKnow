//! Tests of the chat widgets.

use super::*;

#[test]
fn overheard_lines_show_their_speaker_when_known() {
    let font = Font::proportional();
    let known = ent(&font, &line("Kan to Alta", "the grain is late", Source::Overheard, None), 400);
    assert_eq!(known.prefix, "Kan to Alta:");
    assert!(known.pw > 0 && known.tone == Tone::Dim);
    let unseen = ent(&font, &line("", "the grain is late", Source::Overheard, None), 200);
    assert!(unseen.prefix.is_empty() && unseen.pw == 0);
}

#[test]
fn stream_labels_cut_descriptions_and_keep_names() {
    assert_eq!(short_speaker("Ada Vance"), "Ada Vance");
    assert_eq!(short_speaker("an old woman"), "old woman");
    assert_eq!(short_speaker("a tall, thin man"), "tall, thin man");
    // Two strangers of one build are told apart by the end of the description.
    let a = short_speaker("a broad middle-aged balding keeper in orange");
    let b = short_speaker("a broad middle-aged balding stranger in yellow");
    assert_ne!(a, b);
    assert_eq!(a, "..keeper in orange");
    assert!(b.ends_with("in yellow"), "{b}");
    for full in ["a broad middle-aged balding stranger in orange", "an old woman in a grey shawl with a basket", "a man in a long brown coat with a hat"] {
        let s = short_speaker(full);
        assert!(s.chars().count() <= LABEL_MOST, "{s}");
        assert!(s.starts_with(".."), "{s}");
        assert!(full.ends_with(s.trim_start_matches("..")), "{s} is not the end of {full}");
    }
    // A single word too long for the room is cut inside: the only case that is.
    assert_eq!(short_speaker("a supercalifragilisticexpialidocious").chars().count(), LABEL_MOST);
}

#[test]
fn the_stream_height_grows_with_its_lines() {
    let font = Font::proportional();
    let mut c = Chat::new();
    let empty = lines_height(&font, &c, 400);
    c.push(ThreadId::Here, "", line("You", "Hello.", Source::Said, None));
    let one = lines_height(&font, &c, 400);
    assert_eq!(one, empty + font.line + 3);
    c.push(ThreadId::Here, "", line("You", &"word ".repeat(80), Source::Said, None));
    assert!(lines_height(&font, &c, 400) > one + 2 * font.line);
    assert!(lines_height(&font, &c, 200) > lines_height(&font, &c, 400));
}

#[test]
fn each_source_has_its_tone() {
    let font = Font::proportional();
    let tone = |source| ent(&font, &line("You", "words", source, None), 400).tone;
    assert_eq!(tone(Source::Said), Tone::You);
    assert_eq!(tone(Source::Called), Tone::Call);
    assert_eq!(tone(Source::Seen), Tone::Dim);
    assert_eq!(tone(Source::Told), Tone::Plain);
    assert_eq!(tone(Source::Read), Tone::Plain);
    assert_eq!(ent(&font, &line("You", "call: hi", Source::Called, None), 400).prefix, "You:");
    assert!(ent(&font, &line("", "A cart goes by.", Source::Seen, None), 400).prefix.is_empty());
}

#[test]
fn a_speaker_takes_half_the_width_before_it_is_shortened() {
    let font = Font::proportional();
    let e = ent(&font, &line("Malin Marler", "Good day to you.", Source::Told, None), 246);
    assert_eq!(e.prefix, "Malin Marler:");
    // When the speaker and the first word do not fit together, the text hangs below.
    let tw = 246 - 18;
    let long = "extraordinarilyextraordinarily";
    let e = ent(&font, &line("Malin Marler", long, Source::Told, None), 246);
    assert!(font.measure(long, 1) <= tw && font.measure(long, 1) > tw - e.pw);
    assert_eq!(e.ls[0], "");
    assert_eq!(e.ls[1], long);
}

#[test]
fn chat_lines_scroll_by_key_and_never_past_the_first_line() {
    let away = (-1, -1);
    let n = chat().opened().lines.len() as i32;
    assert!(n > 20);
    let (zero, pic0) = scrolled(&[], 0, away, true, 0);
    assert_eq!(zero, 0);
    // Up goes back one line per press, Down comes forward, never below 0.
    let (s, pic1) = scrolled(&[Nav::Up], 0, away, true, 0);
    assert_eq!(s, 1);
    assert_ne!(pic0, pic1, "the picture does not move");
    assert_eq!(scrolled(&[Nav::Up, Nav::Up, Nav::Down], 0, away, true, 0).0, 1);
    assert_eq!(scrolled(&[Nav::Down], 0, away, true, 0).0, 0);
    assert_eq!(scrolled(&[Nav::Down, Nav::Down], 0, away, true, 1).0, 0);
    // Without the keys nothing moves.
    assert_eq!(scrolled(&[Nav::Up], 0, away, false, 0).0, 0);
    // Never past the first line, however many presses or however far it was.
    assert_eq!(scrolled(&vec![Nav::Up; 500], 0, away, true, 0).0, n - 1);
    assert_eq!(scrolled(&[], 0, away, true, 9999).0, n - 1);
    assert_eq!(scrolled(&[], 0, away, true, -5).0, 0);
    // With the first line the only one in view, the sign for newer lines is drawn.
    let (_, first) = scrolled(&[], 0, away, true, n - 1);
    assert_ne!(first, pic0);
    // Left and Right are not the lines' keys.
    assert_eq!(scrolled(&[Nav::Left, Nav::Right], 0, away, true, 3).0, 3);
}

#[test]
fn chat_lines_scroll_by_the_wheel_only_with_the_pointer_over_them() {
    let over = (100, 80);
    let (s, _) = scrolled(&[], 1, over, false, 0);
    assert_eq!(s, 1, "the wheel works without the keys");
    assert_eq!(scrolled(&[], 2, over, true, 0).0, 2);
    assert_eq!(scrolled(&[], 9, over, true, 0).0, 3, "three lines at most a frame");
    assert_eq!(scrolled(&[], -1, over, true, 4).0, 3);
    assert_eq!(scrolled(&[], -1, over, true, 0).0, 0);
    assert_eq!(scrolled(&[], 1, (250, 80), true, 0).0, 0, "the pointer is beside it");
    assert_eq!(scrolled(&[], 1, (100, 150), true, 0).0, 0, "the pointer is below it");
    let n = chat().opened().lines.len() as i32;
    assert_eq!(scrolled(&[], 3, over, true, n - 2).0, n - 1);
    assert!(scrolled(&[], 1, over, true, 0).1 != scrolled(&[], 0, over, true, 0).1);
}

#[test]
fn a_line_with_a_portrait_draws_it_in_the_margin() {
    let (th, font, inp) = (theme(), Font::proportional(), Input::default());
    let draw = |who: Option<u32>, with: bool| {
        let mut c = Chat::new();
        let mut l = line("Ada", "Good day.", Source::Told, None);
        l.who = who;
        c.push(ThreadId::Here, "", l);
        if with {
            c.set_portrait(7, Portrait { w: 10, px: vec![5; 100].into(), clear: 0 });
        }
        let r = Rect::new(20, 20, 220, 120);
        let mut buf = Buffer::new(300, 200);
        let mut p = Painter::new(&mut buf);
        let mut ui = Ui::docked(&mut p, &th, &font, &inp, r, true);
        let mut s = 0;
        lines(&mut ui, r, &c, false, &mut s);
        buf.px
    };
    let plain = draw(None, true);
    assert_eq!(plain, draw(Some(7), false), "a speaker without a portrait draws as none");
    assert_ne!(plain, draw(Some(7), true));
}

#[test]
fn a_short_thread_does_not_scroll() {
    let (th, font, inp) = (theme(), Font::proportional(), Input { pointer: Pointer { x: 100, y: 80, wheel: 3, ..Default::default() }, nav: vec![Nav::Up] });
    let mut c = Chat::new();
    c.push(ThreadId::Here, "", line("", "one", Source::Happened, None));
    let r = Rect::new(20, 20, 220, 120);
    let mut buf = Buffer::new(300, 200);
    let mut p = Painter::new(&mut buf);
    let mut ui = Ui::docked(&mut p, &th, &font, &inp, r, true);
    let mut s = 0;
    lines(&mut ui, r, &c, true, &mut s);
    assert_eq!(s, 0);
    let empty = Chat::new();
    lines(&mut ui, r, &empty, true, &mut s);
    assert_eq!(s, 0);
}
