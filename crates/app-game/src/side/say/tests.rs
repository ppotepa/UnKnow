use super::*;

fn typed(e: &mut Editor, s: &str) {
    for c in s.chars() {
        e.insert(c);
    }
}

#[test]
fn a_skin_tone_emoji_and_a_family_and_a_flag_are_one_cluster_each() {
    for s in ["👍🏽", "👨\u{200D}👩\u{200D}👧\u{200D}👦", "🇵🇱", "e\u{301}", "❤\u{FE0F}", "1\u{FE0F}\u{20E3}"] {
        assert_eq!(boundaries(s), vec![0, s.len()], "{s:?}");
    }
    // Two flags are two clusters; a letter next to an emoji is another.
    assert_eq!(boundaries("🇵🇱🇩🇪").len(), 3);
    assert_eq!(boundaries("a👍🏽b").len(), 4);
    assert_eq!(boundaries(""), vec![0]);
}

#[test]
fn backspace_removes_a_whole_cluster_and_the_rest_stays_byte_for_byte() {
    let mut e = Editor::default();
    typed(&mut e, "Hi 👍🏽");
    e.backspace();
    assert_eq!(e.text(), "Hi ");
    let family = "👨\u{200D}👩\u{200D}👧";
    typed(&mut e, family);
    assert_eq!(e.text(), format!("Hi {family}"));
    e.backspace();
    assert_eq!(e.text(), "Hi ");
    typed(&mut e, "zażółć 🙂");
    assert_eq!(e.text(), "Hi zażółć 🙂");
    e.backspace();
    e.backspace();
    assert_eq!(e.text(), "Hi zażółć");
}

#[test]
fn paste_inserts_at_the_cursor_and_is_cut_at_a_cluster_boundary() {
    let mut e = Editor::default();
    typed(&mut e, "ab");
    e.left();
    assert_eq!(e.paste("Hi 👍🏽 there"), 11);
    assert_eq!(e.text(), "aHi 👍🏽 thereb");
    assert_eq!(e.cursor(), 1 + "Hi 👍🏽 there".len());
    let mut e = Editor::default();
    e.paste("Hi 👍🏽 there");
    assert_eq!(e.text(), "Hi 👍🏽 there");
    e.paste("line\nbreak\t");
    assert_eq!(e.text(), "Hi 👍🏽 thereline break ");
    // Room for one more character only: a two-character cluster does not fit and is not split.
    let mut e = Editor::default();
    e.paste(&"a".repeat(MAX_CHARS - 1));
    assert_eq!(e.paste("👍🏽x"), 0);
    assert_eq!(e.text().chars().count(), MAX_CHARS - 1);
    assert_eq!(e.paste("bc"), 1);
    assert_eq!(e.text().chars().count(), MAX_CHARS);
    assert!(e.text().ends_with('b'));
    // A long paste into an empty line stops exactly at the limit.
    let mut e = Editor::default();
    e.paste(&"👍🏽".repeat(150));
    assert_eq!(e.text().chars().count(), 200);
    assert_eq!(boundaries(e.text()).len(), 101);
}

#[test]
fn the_cursor_moves_by_cluster_and_edits_in_the_middle() {
    let mut e = Editor::default();
    typed(&mut e, "a👍🏽b");
    e.left();
    e.left();
    assert_eq!(e.cursor(), 1);
    e.right();
    assert_eq!(e.cursor(), 1 + "👍🏽".len());
    e.left();
    e.delete();
    assert_eq!(e.text(), "ab");
    e.insert('X');
    assert_eq!(e.text(), "aXb");
    e.home();
    assert_eq!(e.cursor(), 0);
    e.backspace();
    assert_eq!(e.text(), "aXb");
    e.end();
    e.delete();
    assert_eq!(e.text(), "aXb");
    assert_eq!(e.take(), "aXb");
    assert_eq!((e.text(), e.cursor()), ("", 0));
}

#[test]
fn a_line_holds_at_most_two_hundred_characters_and_no_control_characters() {
    let mut e = Editor::default();
    for _ in 0..250 {
        e.insert('a');
    }
    assert_eq!(e.text().chars().count(), MAX_CHARS);
    assert!(!e.insert('b'));
    let mut e = Editor::default();
    assert!(!e.insert('\n') && !e.insert('\u{8}') && !e.insert('\t'));
    assert_eq!(e.text(), "");
}

#[test]
fn what_the_font_lacks_is_drawn_as_one_box_per_cluster() {
    assert_eq!(shown("Hello"), "Hello");
    assert_eq!(shown("Hi 👍🏽!"), "Hi \u{FFFD}!");
    assert_eq!(shown("zażółć"), "zażółć");
    assert_eq!(shown("🇵🇱 👨\u{200D}👩\u{200D}👧"), "\u{FFFD} \u{FFFD}");
    assert_eq!(shown("😀"), "😀", "a single character the font lacks is drawn as the box by the font");
}

#[test]
fn typed_text_keeps_non_ascii() {
    let mut e = Editor::default();
    typed(&mut e, "Zażółć gęślą ßæø “ok” – …");
    assert_eq!(e.text(), "Zażółć gęślą ßæø “ok” – …");
    assert_eq!(e.cursor(), e.text().len());
    let drawn = shown(e.text());
    assert_eq!(drawn, e.text(), "every letter is drawn as itself");
    assert!(drawn.chars().all(present::font::covers), "a letter of the line has no glyph");
}

#[test]
fn the_key_hints_fit_the_third_of_the_width_and_always_name_esc() {
    let font = pane::Font::proportional();
    assert_eq!(keys_for(&font, 10_000), "Enter say  /c call  Esc cancel");
    assert_eq!(keys_for(&font, 0), "");
    for w in [640, 960] {
        let keys = keys_for(&font, w / 3);
        assert!(keys.contains("Esc"), "{w}: {keys:?}");
        assert!(font.measure_as(keys, Role::Body) <= w / 3, "{w}: {keys:?} is wider than its third");
    }
}

#[test]
fn the_head_is_short_and_a_long_name_is_cut_with_two_dots() {
    let long = "a broad middle-aged balding stranger in yellow";
    assert_eq!(head_name("Kan"), "Kan");
    assert_eq!(head_name("abcdefghijklmnopqr"), "abcdefghijklmnopqr");
    assert_eq!(head_name("abcdefghijklmnopqrs"), "abcdefghijklmnop..");
    // A description loses its article and keeps its end: strangers of one build differ there.
    assert_eq!(head_name(long), "..stranger in yellow");
    assert_eq!(head_name("a tall man"), "tall man");
    assert!(head_name(long).chars().count() <= pane::widgets::LABEL_MOST);
    assert_eq!(head_text(None, false, 0), "To nobody:");
    assert_eq!(head_text(None, false, 3), "To 3 near:");
    assert_eq!(head_text(None, true, 3), "Call:");
    assert_eq!(head_text(Some("Kan"), false, 3), "To Kan:");
    assert_eq!(head_text(Some(long), false, 0), "To ..stranger in yellow:");
    // The full label is shown above the row only when the head had to cut the name.
    assert_eq!(note_text(Some("Kan")), None);
    assert_eq!(note_text(None), None);
    assert_eq!(note_text(Some(long)), Some(format!("To {long}:")));
}

#[test]
fn the_box_keeps_sixty_percent_of_the_row_with_a_long_name() {
    let font = pane::Font::proportional();
    let long = "a broad middle-aged balding stranger in yellow";
    for (w, h) in [(640, 480), (960, 540)] {
        let r = Rect::new(0, 0, w, box_height(&font));
        for name in [Some("Kan"), Some(long), None] {
            let head = head_text(name.map(head_name).as_deref(), false, 2);
            let row = row_layout(&font, r, &head, "17/200", true);
            assert!(row.boxr.w * 100 >= w * BOX_PERCENT, "{w}x{h} {head:?}: the box is {} wide", row.boxr.w);
            assert!(row.boxr.x + row.boxr.w <= row.count_x, "{w}x{h} {head:?}: the box runs into the count");
            if !row.keys.is_empty() {
                assert!(row.keys_x >= row.boxr.x + row.boxr.w, "{w}x{h}: the keys run into the box");
            }
            // With the keys held back (a note line has them) the box takes their room.
            let bare = row_layout(&font, r, &head, "17/200", false);
            assert!(bare.keys.is_empty() && bare.boxr.w >= row.boxr.w, "{w}x{h} {head:?}");
        }
    }
}

#[test]
fn a_pasted_line_break_is_a_space_and_never_joins_two_words() {
    let mut e = Editor::default();
    e.paste("one\r\ntwo\nthree\rfour\tfive\u{1}");
    assert_eq!(e.text(), "one two three four five");
}

#[test]
fn a_draft_wraps_after_a_space_and_the_rows_join_end_to_start() {
    let font = pane::Font::proportional();
    let text: Vec<char> = "the grain is late again this week and the cart has not come".chars().collect();
    assert_eq!(draft_rows(&font, &[], 100), vec![(0, 0)]);
    let one = draft_rows(&font, &text, 10_000);
    assert_eq!(one, vec![(0, text.len())]);
    let rows = draft_rows(&font, &text, 90);
    assert!(rows.len() > 2);
    assert_eq!((rows[0].0, rows.last().unwrap().1), (0, text.len()));
    for w in rows.windows(2) {
        assert_eq!(w[0].1, w[1].0);
    }
    for &(a, b) in &rows {
        let w: i32 = text[a..b].iter().map(|&c| font.advance_as(c, Role::Body)).sum();
        assert!(w <= 90, "a row of {w} px");
        // A break falls after a space where the row had one.
        if b < text.len() && text[a..b].contains(&' ') {
            assert_eq!(text[b - 1], ' ');
        }
    }
    // A word wider than the row is cut where it stands.
    let long: Vec<char> = "x".repeat(60).chars().collect();
    assert!(draft_rows(&font, &long, 50).len() > 1);
}

// ---- packets 1G1 to 1G6: the keyboard, the head, the dots, the names ----

use crate::known::How;
use crate::{parse_options, session};

/// A living game with the player one tile from an outdoor townsperson, the name not learnt.
pub(super) fn beside_someone() -> (Game, PersonId) {
    let mut g = session(&parse_options(&[]), false);
    g.hints_on = false;
    let a = (0..g.player.0).map(PersonId).find(|&p| g.sim.bodies()[p.index()].inside.is_none()).expect("nobody is outdoors");
    let at = g.tile_of(a);
    g.x = (at.x + 1) * g.tile + g.tile / 2;
    g.y = at.y * g.tile + g.tile / 2;
    g.sim.set_player(g.player_tile());
    (g, a)
}

fn first_name(g: &Game, p: PersonId) -> String {
    g.sim.world().person(p).name.split(' ').next().unwrap().to_string()
}

#[test]
fn tab_leaves_the_box_and_keeps_the_draft_and_esc_drops_it() {
    let (mut g, _) = beside_someone();
    g.open_line();
    for c in "Hello th".chars() {
        g.typed(c);
    }
    assert!(key(&mut g, Key::Menu, true));
    assert!(!typing(&g), "Tab leaves the box");
    assert_eq!(g.say.editor.text(), "Hello th", "the draft is kept");
    // T opens the box again on the same draft.
    g.open_line();
    assert!(typing(&g));
    assert_eq!(g.say.editor.text(), "Hello th");
    assert!(key(&mut g, Key::Cancel, true));
    assert_eq!(g.say.editor.text(), "", "Esc drops it");
}

#[test]
fn up_recalls_the_lines_sent_and_down_walks_back_to_an_empty_box() {
    let (mut g, _) = beside_someone();
    for line in ["Good day.", "Any bread?"] {
        g.open_line();
        for c in line.chars() {
            g.typed(c);
        }
        g.typed('\r');
        assert!(!typing(&g) && g.say.editor.text().is_empty());
    }
    g.open_line();
    assert!(key(&mut g, Key::Up, true));
    assert_eq!(g.say.editor.text(), "Any bread?", "Up recalls the last line sent");
    assert!(key(&mut g, Key::Up, true));
    assert_eq!(g.say.editor.text(), "Good day.");
    assert!(key(&mut g, Key::Up, true));
    assert_eq!(g.say.editor.text(), "Good day.", "no line before the first");
    assert!(key(&mut g, Key::Down, true));
    assert_eq!(g.say.editor.text(), "Any bread?");
    assert!(key(&mut g, Key::Down, true));
    assert_eq!(g.say.editor.text(), "", "past the newest the box is empty");
    // The same line twice is kept once.
    g.say.editor.set("Any bread?");
    g.typed('\r');
    g.open_line();
    key(&mut g, Key::Up, true);
    key(&mut g, Key::Up, true);
    assert_eq!(g.say.editor.text(), "Good day.");
}

#[test]
fn shift_does_not_change_enter_and_a_call_is_the_slash_command() {
    let (mut g, a) = beside_someone();
    // The run key held when T is pressed is let go of: a line typed after it is a plain say.
    g.set_running(true);
    g.open_line();
    assert!(!g.running);
    assert!(!g.say.to.is_some_and(|p| p != a));
    for c in "Hello there".chars() {
        g.typed(c);
    }
    g.typed('\r');
    let said = g.life.chat().emissions().last().expect("an emission").volume;
    assert_eq!(said, Volume::Say, "Enter says");
    g.open_line();
    for c in "/c Help!".chars() {
        g.typed(c);
    }
    assert_eq!(head_of(&g), "Call:");
    g.typed('\r');
    assert_eq!(g.life.chat().emissions().last().unwrap().volume, Volume::Call);
}

#[test]
fn the_head_says_who_hears_and_follows_a_typed_name() {
    let (mut g, a) = beside_someone();
    let name = first_name(&g, a);
    g.open_line();
    // Nobody named: the head counts who is in reach.
    let near = slash::in_reach_count(&g);
    assert!(near >= 1);
    assert_eq!(head_of(&g), format!("To {near} near:"));
    // The name is not learnt yet: it names nobody.
    for c in format!("{name}, hello").chars() {
        g.typed(c);
    }
    assert_eq!(addressee(&g), None);
    g.known.introduce(a, How::Greeted, 0);
    assert_eq!(addressee(&g), Some(a));
    assert_eq!(head_of(&g), format!("To {name}:"));
    // The head follows the typing: with the name gone it counts again.
    for _ in 0..name.chars().count() + 2 {
        g.typed('\u{8}');
    }
    for c in "hello".chars() {
        g.typed(c);
    }
    assert_eq!(head_of(&g), format!("To {near} near:"));
    // A whisper goes to the one it names alone; a command that names nobody is for nobody.
    g.say.editor.take();
    for c in "/w Nobody psst".chars() {
        g.typed(c);
    }
    assert_eq!(head_of(&g), "To nobody:");
}

#[test]
fn the_box_opened_on_a_person_shows_them_on_the_head_and_the_card() {
    let (mut g, a) = beside_someone();
    g.known.introduce(a, How::Greeted, 0);
    g.open_line_to(a);
    assert_eq!(addressee(&g), Some(a));
    assert_eq!(head_of(&g), format!("To {}:", first_name(&g, a)));
    assert_eq!(crate::side::focus::target(&g), Some(crate::game::Target::Person(a)), "the card shows the person talked to");
    // A person who walked out of reach is no longer who the line is for.
    g.x += (slash::REACH_TILES + 3) * g.tile;
    g.sim.set_player(g.player_tile());
    assert!(!slash::in_reach(&g, a));
    assert_eq!(addressee(&g), None);
    assert_ne!(crate::side::focus::target(&g), Some(crate::game::Target::Person(a)));
}

#[test]
fn nobody_turns_to_look_lines_in_the_stream_after_a_line_is_said() {
    let (mut g, _) = beside_someone();
    g.open_line();
    for c in "Hello there".chars() {
        g.typed(c);
    }
    g.typed('\r');
    for _ in 0..200 {
        g.step();
    }
    assert!(g.lines.today().iter().all(|l| !l.text.contains("turn to look") && !l.text.contains("turns to look")));
    let chat = crate::side::chat::model(&g);
    assert!(chat.threads().iter().flat_map(|t| &t.lines).all(|l| !l.text.starts_with("Saw")));
}

#[test]
fn a_reply_to_the_player_is_plain_ink_and_whispers_and_calls_are_marked() {
    use pane::chat::Source as S;
    let (mut g, a) = beside_someone();
    let day = g.sim.now().day() as u32;
    let me = g.player;
    let push = |g: &mut Game, second: u32, source: Source, who: PersonId, text: &str| {
        g.lines.push(crate::lines::Line { day, second, thread: Thread::Here, source, speaker: Some(who), text: text.into(), claim: None });
    };
    push(&mut g, 10, Source::Said, me, "whisper to Kan: psst");
    push(&mut g, 20, Source::Said, me, "call: Help!");
    push(&mut g, 30, Source::Heard, a, "Good day to you.");
    push(&mut g, 40, Source::Heard, a, "The weather is turning.");
    g.hearing.speech.mark_reply_for_test(day, 30, a);
    let chat = crate::side::chat::model(&g);
    let lines = &chat.threads()[0].lines;
    assert_eq!(lines.iter().map(|l| l.source).collect::<Vec<_>>(), [S::Said, S::Called, S::Told, S::Overheard]);
    assert!(lines[0].text.starts_with("whisper to Kan: "), "a whisper is marked by its channel");
}

#[test]
fn a_pending_reply_shows_three_dots_over_the_villager_until_one_speaks() {
    let (mut g, a) = beside_someone();
    g.known.introduce(a, How::Greeted, 0);
    g.open_line_to(a);
    for c in "Hello, how is the weather today?".chars() {
        g.typed(c);
    }
    g.typed('\r');
    let mut frame = crate::screen::test_frame();
    let mut seen = false;
    let mut due = 0;
    for _ in 0..400 {
        if g.life.chat().reply_pending(g.player) && g.say.waiting.contains(&a) {
            due += 1;
            let c = present::canvas::Canvas::new(&mut frame);
            let boxes = crate::bubbles::rects(&c, &g, g.camera());
            let (x, y) = g.feet(a);
            let (cx, cy) = g.camera();
            seen |= boxes.iter().any(|b| (b.0..b.0 + b.2 + 40).contains(&(x - cx)) && b.1 + b.3 <= y - cy);
        }
        g.step();
    }
    assert!(due > 0, "no reply was due to the line");
    assert!(seen, "a reply was due for {due} frames and no dots were placed over the villager");
}

#[test]
fn a_name_a_villager_says_in_the_players_hearing_makes_the_stranger_named() {
    let (mut g, a) = beside_someone();
    let name = first_name(&g, a);
    assert!(!g.known.named(a) && !g.known.recognised(a));
    // A line that names someone else, said to the player, is told: the name is heard, the face not tied.
    let other = (0..g.player.0).map(PersonId).find(|&p| p != a && first_name(&g, p) != name).unwrap();
    let other_name = first_name(&g, other);
    g.learn_names(a, &format!("Have you met {other_name}? A good baker."), true, true);
    assert!(g.known.named(other) && !g.known.recognised(other));
    assert_eq!(g.known.get(other).unwrap().name.unwrap().how, How::Told(a));
    // The speaker's own name, said near and seen, is learnt with the face.
    g.learn_names(a, &format!("My name is {name}."), true, true);
    assert!(g.known.named(a) && g.known.recognised(a), "the stranger is named");
    // A word that opens a sentence is not a name unless a comma follows it.
    let (mut h, b) = beside_someone();
    let n = first_name(&h, b);
    h.learn_names(b, &format!("{n} you say"), false, true);
    assert!(!h.known.named(b), "an opening word is not a name");
    h.learn_names(b, &format!("{n}, come in."), false, true);
    assert!(h.known.named(b));
}

#[test]
fn a_villager_who_says_their_name_in_the_players_hearing_becomes_named_end_to_end() {
    let (mut g, a) = beside_someone();
    let name = first_name(&g, a);
    assert!(!g.known.named(a));
    g.sync_known();
    g.sync_stand();
    let at = g.tile_of(a);
    let from = Stand { who: a, place: g.sim.bodies()[a.index()].inside, tile: at };
    let id = g.life.next_line_id();
    let utter = Utter { id, speaker: a, from, text: format!("Good day to you. My name is {name}."), volume: Volume::Say, to: None };
    {
        let mut cx = Ctx { sim: &mut g.sim, soc: &mut g.soc, board: &mut g.board };
        g.life.say(utter, &mut cx);
    }
    g.project_speech();
    assert!(g.known.named(a), "the villager said their name aloud beside the player");
}

// ---- card B06B: what a resident the leader told says to a typed question ----

/// A living game with a neurotic leader, run until the leader has hired or ordered someone who is outdoors, with the player one tile
/// from them and their name learnt. Returns the game, the one told and the leader who gave the order.
///
/// What is the same as the headless paths (`chatlab` `say_from`, the dialogue lab's `say_aimed`): all three build one `Utter` (speaker, stand,
/// volume, addressee) and call `Life::say`, so the line, the stands and the delivery rules are one. What only the game does, and the headless
/// paths cannot be made to do: the names the player has learnt decide who a line is addressed to (`sync_known`, `slash::vocative`); the
/// player's purse is the real one (`sync_stand`, not the lab's `PURSE`); replies wait on frames (`step`, `waiting_on`) and not on one-second
/// ticks; the town runs on the game's own clock, so its hour and its people in reach are its own. The game is therefore not matched seed for
/// seed with a lab run: it is checked here only for the typed consequence.
fn beside_the_one_the_leader_told() -> (Game, PersonId, PersonId) {
    let args: Vec<String> = ["--seed", "1", "--living", "on"].iter().map(|a| a.to_string()).collect();
    let mut g = crate::session(&parse_options(&args), false);
    g.hints_on = false;
    // the switches of the launched game (`--organic all`); a test's own arguments give none
    g.life.set_organic(town::features::Organic::all());
    g.enable_leader(overmind::leader::Character::from_neuroticism(90));
    for _ in 0..40 {
        g.catch_up_town(86_400);
        let told = g.chain.as_ref().unwrap().issued.iter().find(|i| g.sim.bodies()[i.to.index()].inside.is_none()).copied();
        if let Some(i) = told {
            let at = g.tile_of(i.to);
            g.x = (at.x + 1) * g.tile + g.tile / 2;
            g.y = at.y * g.tile + g.tile / 2;
            g.sim.set_player(g.player_tile());
            g.known.introduce(i.to, How::Greeted, 0);
            return (g, i.to, i.by);
        }
    }
    panic!("the leader told nobody who was outdoors in forty days");
}

/// Types `line` (to the one beside the player) and lets the game run on; what `who` said to the player after it.
/// The chat keeps only its last 256 emissions, so what is new is counted by the running total, not by the length.
fn said_back(g: &mut Game, who: PersonId, line: &str) -> Vec<String> {
    let before = g.life.chat().totals().0;
    g.open_line_to(who);
    for c in line.chars() {
        g.typed(c);
    }
    g.typed('\r');
    for _ in 0..600 {
        g.step();
    }
    let kept = g.life.chat().emissions();
    let new = (g.life.chat().totals().0.saturating_sub(before) as usize).min(kept.len());
    kept[kept.len() - new..].iter().filter(|e| e.speaker == who).map(|e| e.surface.clone()).collect()
}

#[test]
fn a_resident_the_leader_told_names_the_leader_who_gave_the_order_after_the_office_changes_hands() {
    let (mut g, who, by) = beside_the_one_the_leader_told();
    // The office passes to someone else before the question: the answer must still be the one who gave the order.
    let next = {
        let chain = g.chain.as_mut().unwrap();
        chain.change_leader(&g.soc, overmind::leader::Character::from_neuroticism(10)).expect("another person can hold the office")
    };
    assert_ne!(by, next);
    g.life.show_tasks(g.chain.as_ref().unwrap());
    let (old, new) = (first_name(&g, by), first_name(&g, next));
    let heard = said_back(&mut g, who, "Who asked you?");
    assert!(!heard.is_empty(), "the resident answered the typed line");
    assert!(heard.iter().any(|t| t.contains(&old)), "it names {old}, who gave the order that morning: {heard:?}");
    if old != new {
        assert!(heard.iter().all(|t| !t.contains(&new)), "never {new}, who holds the office now: {heard:?}");
    }
}

#[test]
fn a_reply_to_the_player_shows_at_least_sixty_frames_after_its_dots_began() {
    let (mut g, a) = beside_someone();
    g.known.introduce(a, How::Greeted, 0);
    g.open_line_to(a);
    for c in "Hello, how is the weather today?".chars() {
        g.typed(c);
    }
    g.typed('\r');
    let (mut first_dots, mut shown_at) = (None, None);
    for _ in 0..600 {
        let dots = (g.life.chat().reply_pending(g.player) && g.say.waiting.contains(&a)) || g.hearing.speech.holding().contains(&a);
        if dots && first_dots.is_none() {
            first_dots = Some(g.age);
        }
        if shown_at.is_none() && g.hearing.speech.bubbles.iter().any(|b| b.who == a && matches!(b.mark, crate::bubbles::Mark::Words(_))) {
            shown_at = Some(g.age);
        }
        g.step();
    }
    let (dots, shown) = (first_dots.expect("no dots were shown"), shown_at.expect("the reply never showed"));
    assert!(shown - dots >= 60, "the reply showed {} frames after the dots began", shown - dots);
}

#[test]
fn a_new_town_has_its_opening_requests_on_the_first_morning() {
    let args: Vec<String> = ["--seed", "1", "--living", "on"].iter().map(|a| a.to_string()).collect();
    let mut g = crate::session(&parse_options(&args), false);
    let before = g.life.requests().len();
    g.post_opening();
    assert!(g.life.requests().len() > before, "{before}");
}

#[test]
fn a_resident_knows_who_the_mayor_is_on_the_first_day() {
    let args: Vec<String> = ["--seed", "1", "--living", "on"].iter().map(|a| a.to_string()).collect();
    let mut g = crate::session(&parse_options(&args), false);
    g.hints_on = false;
    g.life.set_organic(town::features::Organic::all());
    g.enable_leader(overmind::leader::Character::from_neuroticism(90));
    let who = (0..g.player.0)
        .map(PersonId)
        .find(|p| g.sim.bodies()[p.index()].inside.is_none() && g.sim.bodies()[p.index()].activity != world::Activity::Sleep)
        .expect("someone is awake outdoors at noon");
    let at = g.tile_of(who);
    g.x = (at.x + 1) * g.tile + g.tile / 2;
    g.y = at.y * g.tile + g.tile / 2;
    g.sim.set_player(g.player_tile());
    g.known.introduce(who, How::Greeted, 0);
    let said = said_back(&mut g, who, "Who is the mayor?");
    assert!(said.iter().any(|t| t.ends_with("is the mayor.") || t == "I am the mayor."), "{said:?}");
}
