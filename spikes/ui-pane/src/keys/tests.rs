use super::*;

fn w() -> Focus {
    Focus::new()
}

#[test]
fn rule1_walking_works_unless_a_window_holds() {
    let mut f = w();
    f.set_near(true);
    for h in [Holder::World, Holder::Book, Holder::Chat] {
        f.holder = h;
        assert_eq!(f.press(Key::Walk(Dir::Left)), Outcome::Walk(Dir::Left));
    }
    f.press(Key::Talk);
    assert!(f.talk_open() && f.holder() == Holder::Composer);
    assert_eq!(f.press(Key::Walk(Dir::Up)), Outcome::Walk(Dir::Up));
    f.open_window(3);
    assert_eq!(f.press(Key::Walk(Dir::Up)), Outcome::Nothing);
}

#[test]
fn rule2_arrows_never_walk() {
    let mut f = w();
    assert_eq!(f.press(Key::Cursor(Dir::Down)), Outcome::Focus(Holder::Book));
    assert_eq!(f.press(Key::Cursor(Dir::Down)), Outcome::Cursor(Holder::Book, Dir::Down));
    // With a talk open, the side that answers is the composer.
    let mut g = w();
    g.set_near(true);
    g.press(Key::Talk);
    g.holder = Holder::World;
    assert_eq!(g.press(Key::Cursor(Dir::Up)), Outcome::Focus(Holder::Composer));
    for k in Key::ALL {
        if let Key::Cursor(_) = k {
            let mut f = w();
            assert!(!matches!(f.press(k), Outcome::Walk(_)));
        }
    }
}

#[test]
fn rule3_talk_and_esc() {
    let mut f = w();
    assert_eq!(f.press(Key::Talk), Outcome::Nothing, "nobody near");
    f.set_near(true);
    f.press(Key::Cursor(Dir::Up)); // book
    assert_eq!(f.press(Key::Talk), Outcome::OpenTalk);
    assert_eq!(f.holder(), Holder::Composer);
    assert!(f.talk_open());
    assert_eq!(f.press(Key::Back), Outcome::EndTalk);
    assert_eq!(f.holder(), Holder::Book);
    assert!(!f.talk_open());
    assert_eq!(f.press(Key::Back), Outcome::Focus(Holder::World));
    // From the world, and back to the world.
    assert_eq!(f.press(Key::Talk), Outcome::OpenTalk);
    assert_eq!(f.press(Key::Back), Outcome::EndTalk);
    assert_eq!(f.holder(), Holder::World);
}

#[test]
fn rule4_windows_take_and_return_the_keys() {
    let mut f = w();
    f.press(Key::Cursor(Dir::Up));
    f.open_window(7);
    assert_eq!(f.holder(), Holder::Window(7));
    f.open_window(9);
    assert_eq!(f.holder(), Holder::Window(9));
    assert_eq!(f.press(Key::Back), Outcome::Close(9));
    assert_eq!(f.holder(), Holder::Window(7));
    assert_eq!(f.press(Key::Back), Outcome::Close(7));
    assert_eq!(f.holder(), Holder::Book);
}

#[test]
fn rule5_esc_in_the_world_does_nothing() {
    let mut f = w();
    assert_eq!(f.press(Key::Back), Outcome::Nothing);
    assert_eq!(f.holder(), Holder::World);
    assert!(f.stack().is_empty());
}

#[test]
fn rule6_tab_letters() {
    let mut f = w();
    assert_eq!(f.press(Key::Tab(BookTab::Journal)), Outcome::OpenTab(BookTab::Journal));
    assert_eq!((f.holder(), f.tab()), (Holder::Book, BookTab::Journal));
    f.press(Key::Switch);
    assert_eq!(f.holder(), Holder::Chat);
    assert_eq!(f.press(Key::Tab(BookTab::People)), Outcome::OpenTab(BookTab::People));
    assert_eq!(f.holder(), Holder::Book);
    f.open_window(1);
    assert_eq!(f.press(Key::Tab(BookTab::Things)), Outcome::Nothing);
    assert_eq!(f.tab(), BookTab::People);
    // The composer keeps letters: a line is being chosen there.
    let mut g = w();
    g.set_near(true);
    g.press(Key::Talk);
    assert_eq!(g.press(Key::Tab(BookTab::Things)), Outcome::Nothing);
    assert_eq!(g.holder(), Holder::Composer);
}

#[test]
fn rule7_tab_moves_between_book_and_chat() {
    let mut f = w();
    assert_eq!(f.press(Key::Switch), Outcome::Focus(Holder::Book));
    assert_eq!(f.press(Key::Switch), Outcome::Focus(Holder::Chat));
    assert_eq!(f.press(Key::Switch), Outcome::Focus(Holder::Book));
    f.set_near(true);
    f.press(Key::Talk);
    f.press(Key::Switch); // composer -> book
    assert_eq!(f.press(Key::Switch), Outcome::Focus(Holder::Chat));
    assert_eq!(f.press(Key::Switch), Outcome::Focus(Holder::Composer));
    f.open_window(2);
    assert_eq!(f.press(Key::Switch), Outcome::Nothing);
}

#[test]
fn rule8_click_gives_the_keys() {
    let mut f = w();
    assert_eq!(f.click(Holder::Chat), Outcome::Focus(Holder::Chat));
    assert_eq!(f.click(Holder::Chat), Outcome::Nothing);
    assert_eq!(f.click(Holder::Book), Outcome::Focus(Holder::Book));
    assert_eq!(f.click(Holder::World), Outcome::Focus(Holder::World));
    assert!(f.stack().is_empty());
    assert_eq!(f.click(Holder::Composer), Outcome::Nothing, "no talk");
    f.set_near(true);
    f.press(Key::Talk);
    f.click(Holder::World);
    assert_eq!(f.click(Holder::Composer), Outcome::Focus(Holder::Composer));
    f.open_window(5);
    assert_eq!(f.click(Holder::World), Outcome::Nothing);
    assert_eq!(f.holder(), Holder::Window(5));
}

#[test]
fn every_key_goes_to_a_word_and_back() {
    for k in Key::ALL {
        assert_eq!(from_word(word(k)), Some(k), "{:?}", k);
    }
    let mut words: Vec<&str> = Key::ALL.iter().map(|k| word(*k)).collect();
    words.sort();
    words.dedup();
    assert_eq!(words.len(), 20);
    for bad in ["", "w", "Space", "Escape", "Z", "X", " E"] {
        assert_eq!(from_word(bad), None, "{:?}", bad);
    }
}

#[test]
fn a_long_scripted_play() {
    use Holder::*;
    use Outcome as O;
    let mut f = w();
    f.set_target(true);
    f.set_near(true);
    let script: [(&str, Outcome, Holder); 14] = [
        ("W", O::Walk(Dir::Up), World),
        ("D", O::Walk(Dir::Right), World),
        ("E", O::Act, World),
        ("T", O::OpenTalk, Composer),
        ("Down", O::Cursor(Composer, Dir::Down), Composer),
        ("Enter", O::Say, Composer),
        ("A", O::Walk(Dir::Left), Composer),
        ("Esc", O::EndTalk, World),
        ("Esc", O::Nothing, World),
        ("J", O::OpenTab(BookTab::Journal), Book),
        ("Tab", O::Focus(Chat), Chat),
        ("Tab", O::Focus(Book), Book),
        ("Esc", O::Focus(World), World),
        ("H", O::Hints(false), World),
    ];
    for (i, (w, out, holder)) in script.iter().enumerate() {
        let k = from_word(w).unwrap();
        assert_eq!(f.press(k), *out, "step {} {}", i, w);
        assert_eq!(f.holder(), *holder, "step {} {}", i, w);
    }
    // Then the board window: open by E, read, close.
    assert_eq!(f.press(Key::Act), Outcome::Act);
    f.open_window(3);
    assert_eq!(f.holder(), Window(3));
    assert_eq!(f.press(Key::Cursor(Dir::Down)), Outcome::Cursor(Window(3), Dir::Down));
    assert_eq!(f.press(Key::Confirm), Outcome::Confirm(Window(3)));
    assert_eq!(f.press(Key::Walk(Dir::Up)), Outcome::Nothing);
    assert_eq!(f.press(Key::Back), Outcome::Close(3));
    assert_eq!(f.holder(), World);
    assert_eq!(f.press(Key::Tab(BookTab::People)), Outcome::OpenTab(BookTab::People));
    assert_eq!(f.press(Key::Switch), Outcome::Focus(Chat));
    assert_eq!(f.press(Key::Back), Outcome::Focus(World));
    assert!(f.stack().is_empty());
    assert!(!f.hints_on());
}

#[test]
fn nothing_panics_and_the_stack_stays_small() {
    let holders = [Holder::World, Holder::Book, Holder::Chat, Holder::Composer, Holder::Window(1)];
    for h in holders {
        for k in Key::ALL {
            for (near, target, talk) in [(false, false, false), (true, true, true)] {
                let mut f = w();
                f.holder = h;
                f.near = near;
                f.target = target;
                f.talk = talk;
                f.press(k);
                let _ = f.context();
                assert!(f.stack().len() <= STACK_MAX);
            }
        }
    }
    // A long pseudo-random play with windows opening now and then.
    let mut f = w();
    f.set_near(true);
    f.set_target(true);
    let mut s: u32 = 12345;
    for i in 0..50_000u32 {
        s = s.wrapping_mul(1664525).wrapping_add(1013904223);
        let r = (s >> 16) as usize;
        match r % 11 {
            0 => f.open_window((r % 5) as u32),
            1 => {
                f.click([Holder::World, Holder::Book, Holder::Chat, Holder::Composer][r % 4]);
            }
            _ => {
                f.press(Key::ALL[r % Key::ALL.len()]);
            }
        }
        assert!(f.stack().len() <= STACK_MAX, "step {}", i);
        let _ = f.context();
    }
}

#[test]
fn strip_matches_press_everywhere() {
    let holders = [Holder::World, Holder::Book, Holder::Chat, Holder::Composer, Holder::Window(1)];
    for h in holders {
        for bits in 0..8u32 {
            let mut f = w();
            f.holder = h;
            f.target = bits & 1 != 0;
            f.near = bits & 2 != 0;
            f.talk = bits & 4 != 0;
            let entries = f.strip_keys();
            let mut covered: Vec<Key> = Vec::new();
            for (label, _, keys) in &entries {
                assert!(!keys.is_empty(), "{} empty", label);
                for k in keys {
                    assert_ne!(f.clone().press(*k), Outcome::Nothing, "{:?} {:?} {}", h, bits, label);
                    covered.push(*k);
                }
            }
            for k in Key::ALL {
                if f.clone().press(k) != Outcome::Nothing {
                    assert!(covered.contains(&k), "{:?} {} not in strip of {:?}", k, bits, h);
                }
            }
            let labels: Vec<&str> = f.strip().iter().map(|e| e.0).collect();
            if matches!(h, Holder::Window(_)) {
                assert!(!labels.contains(&"WASD"));
            }
            if h == Holder::World && bits == 0 {
                assert!(!labels.contains(&"E") && !labels.contains(&"T"));
            }
        }
    }
}

#[test]
fn esc_in_the_composer_goes_back_one_step() {
    // By T: Esc ends the talk.
    let mut f = w();
    f.set_near(true);
    f.press(Key::Talk);
    assert_eq!(f.press(Key::Back), Outcome::EndTalk);
    // By arrow from the world with the talk open: Esc returns, the talk stays.
    let mut f = w();
    f.set_near(true);
    f.press(Key::Talk);
    f.click(Holder::World);
    assert_eq!(f.press(Key::Cursor(Dir::Up)), Outcome::Focus(Holder::Composer));
    assert_eq!(f.press(Key::Back), Outcome::Focus(Holder::World));
    assert!(f.talk_open());
    // By Tab from the chat, and by click from the book.
    f.press(Key::Switch);
    f.press(Key::Switch);
    assert_eq!(f.press(Key::Switch), Outcome::Focus(Holder::Composer));
    assert_eq!(f.press(Key::Back), Outcome::Focus(Holder::Chat));
    assert!(f.talk_open());
    f.click(Holder::Composer);
    assert_eq!(f.press(Key::Back), Outcome::Focus(Holder::Chat));
    assert!(f.talk_open());
    // By T again: the talk ends.
    f.press(Key::Talk);
    assert_eq!(f.press(Key::Back), Outcome::EndTalk);
    assert!(!f.talk_open());
}

#[test]
fn a_holder_names_its_widget_and_the_chat_arrows_say_what_they_do() {
    let mut f = w();
    assert_eq!(f.widget(), None);
    f.press(Key::Switch);
    assert_eq!(f.widget(), Some("book"));
    f.press(Key::Switch);
    assert_eq!(f.widget(), Some("lines"));
    assert_eq!(f.press(Key::Cursor(Dir::Left)), Outcome::Cursor(Holder::Chat, Dir::Left));
    assert_eq!(f.press(Key::Cursor(Dir::Down)), Outcome::Cursor(Holder::Chat, Dir::Down));
    assert!(f.strip().contains(&("Arrows", "thread")));
    f.open_window(1);
    assert_eq!(f.widget(), None);
    let mut g = w();
    g.set_near(true);
    g.press(Key::Talk);
    assert_eq!(g.widget(), Some("composer"));
}

#[test]
fn hints_on_off_agree_through_apply_hints() {
    let mut f = w();
    let mut h = crate::hints::Hints::new();
    for i in 0..7 {
        if i == 3 {
            f.set_near(true);
            f.press(Key::Talk); // in the composer H does nothing
        }
        let o = f.press(Key::Hints);
        apply_hints(&o, &mut h);
        assert_eq!(h.is_on(), f.hints_on(), "after press {}", i);
        if i == 3 {
            f.press(Key::Back);
        }
    }
}

#[test]
fn the_old_hint_strip_differs_from_the_true_one() {
    use crate::hints;
    let ctx = |f: &Focus| hints::keys(&f.context());
    fn labels(v: Vec<(&'static str, &'static str)>) -> Vec<&'static str> {
        v.into_iter().map(|e| e.0).collect()
    }
    // In a window: the old one lists WASD and Tab; the true one does not.
    let mut f = w();
    f.open_window(1);
    assert!(labels(ctx(&f)).contains(&"WASD") && labels(ctx(&f)).contains(&"Tab"));
    let t = labels(f.strip());
    assert!(!t.contains(&"WASD") && !t.contains(&"Tab"));
    // In the book: the old one omits arrows, Enter, Esc and the letters; the true one has them.
    let mut f = w();
    f.press(Key::Switch);
    let old = labels(ctx(&f));
    let t = labels(f.strip());
    for l in ["Arrows", "Enter", "Esc", "CIPRJ"] {
        assert!(!old.contains(&l) && t.contains(&l), "{}", l);
    }
}

#[test]
fn the_strip_fits_one_line_for_every_holder_and_situation() {
    let font = crate::Font::proportional();
    let holders = [Holder::World, Holder::Book, Holder::Chat, Holder::Composer, Holder::Window(1)];
    for h in holders {
        for bits in 0..8u32 {
            let mut f = w();
            f.holder = h;
            f.target = bits & 1 != 0;
            f.near = bits & 2 != 0;
            f.talk = bits & 4 != 0;
            let entries = f.strip();
            // A key is its text plus 8 px of cap; the word follows; entries are 10 px apart.
            let total: i32 = entries.iter().map(|(k, wd)| font.measure(k, 1) + 8 + font.measure(wd, 1)).sum::<i32>()
                + 10 * (entries.len() as i32 - 1).max(0);
            assert!(total <= 560, "{:?} {} -> {} px", h, bits, total);
        }
    }
}

#[test]
fn the_strip_tells_the_truth() {
    let mut f = w();
    f.set_near(true);
    f.set_target(true);
    let c = f.context();
    assert!(c.target && c.can_talk && !c.composing && !c.window_open && c.hints_on);
    f.press(Key::Talk);
    let c = f.context();
    assert!(c.composing && !c.can_talk && !c.target);
    f.press(Key::Back);
    f.open_window(1);
    let c = f.context();
    assert!(c.window_open && !c.target && !c.can_talk);
}
