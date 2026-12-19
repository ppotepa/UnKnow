//! Draws the screen: the lines of the talk (written above the viewport by `main`), and the
//! 12 rows of the viewport: the input box, the status line, and the rows left for the popup.

use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Paragraph};
use ratatui::Frame;

use crate::app::{App, Entry, Kind};
use crate::popup::{Item, Popup};
use crate::settings::{Panel, Row};

/// The widest label the popup aligns its help to; longer labels are cut by the screen edge.
const MAX_LABEL_WIDTH: usize = 28;

/// Rows of the viewport.
pub const HEIGHT: u16 = 12;

/// Columns taken by the prompt `› ` in front of the input.
const PROMPT_WIDTH: usize = 2;

/// The frames of the spinner, shown while the engine works.
const SPINNER: [char; 8] = ['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧'];

/// Colours of the villagers, chosen by name. Cyan is left for the player.
const VILLAGER_COLOURS: [Color; 6] = [
    Color::Green,
    Color::Magenta,
    Color::Yellow,
    Color::Blue,
    Color::LightRed,
    Color::LightGreen,
];

/// Splits text at spaces into lines of at most `width` chars; a longer word is cut.
/// Never returns an empty Vec.
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    let width = width.max(1);
    let mut lines = Vec::new();
    let mut current = String::new();
    let mut current_len = 0;
    for word in text.split(' ') {
        let word_len = word.chars().count();
        let needed = if current_len == 0 {
            word_len
        } else {
            current_len + 1 + word_len
        };
        if needed <= width {
            if current_len > 0 {
                current.push(' ');
                current_len += 1;
            }
            current.push_str(word);
            current_len += word_len;
            continue;
        }
        if current_len > 0 {
            lines.push(std::mem::take(&mut current));
        }
        let mut rest: Vec<char> = word.chars().collect();
        while rest.len() > width {
            lines.push(rest[..width].iter().collect());
            rest.drain(..width);
        }
        current = rest.iter().collect();
        current_len = rest.len();
    }
    if current_len > 0 || lines.is_empty() {
        lines.push(current);
    }
    lines
}

/// The colour of a villager, the same for the same name.
pub fn villager_colour(name: &str) -> Color {
    let sum = name
        .bytes()
        .fold(0usize, |acc, b| acc.wrapping_mul(31).wrapping_add(b as usize));
    VILLAGER_COLOURS[sum % VILLAGER_COLOURS.len()]
}

/// A foreground colour, or no colour at all when the screen's colours are off.
fn paint(colours: bool, colour: Color) -> Style {
    if colours {
        Style::new().fg(colour)
    } else {
        Style::new()
    }
}

/// The lines of one entry for a screen `width` columns wide; continuation lines are indented.
pub fn entry_lines(e: &Entry, width: u16, colours: bool) -> Vec<Line<'static>> {
    let dim = Style::new().add_modifier(Modifier::DIM);
    let red = paint(colours, Color::Red);
    match e.kind {
        Kind::You => block_lines(
            vec![Span::styled("› ".to_string(), paint(colours, Color::Cyan))],
            &e.text,
            Style::new(),
            width,
        ),
        Kind::Villager => {
            let colour = villager_colour(&e.who);
            block_lines(
                vec![
                    Span::styled("● ".to_string(), paint(colours, colour)),
                    Span::styled(
                        e.who.clone(),
                        paint(colours, colour).add_modifier(Modifier::BOLD),
                    ),
                    Span::raw("   "),
                ],
                &e.text,
                Style::new(),
                width,
            )
        }
        Kind::Info => block_lines(
            vec![Span::styled("  ".to_string(), dim)],
            &format!("({})", e.text),
            dim,
            width,
        ),
        Kind::Err => block_lines(
            vec![Span::styled("error: ".to_string(), red)],
            &e.text,
            red,
            width,
        ),
        Kind::Why => block_lines(
            vec![Span::styled(format!("  {}: ", e.who), dim)],
            &e.text,
            dim,
            width,
        ),
    }
}

/// The first line starts with `prefix`; the body is wrapped to the rest of the width, and
/// the following lines are indented by the width of the prefix.
fn block_lines(
    prefix: Vec<Span<'static>>,
    body: &str,
    style: Style,
    width: u16,
) -> Vec<Line<'static>> {
    let prefix_width: usize = prefix
        .iter()
        .map(|span| span.content.chars().count())
        .sum();
    let room = (width as usize).saturating_sub(prefix_width).max(1);
    let indent = " ".repeat(prefix_width);
    wrap(body, room)
        .into_iter()
        .enumerate()
        .map(|(index, piece)| {
            let mut spans = if index == 0 {
                prefix.clone()
            } else {
                vec![Span::raw(indent.clone())]
            };
            spans.push(Span::styled(piece, style));
            Line::from(spans)
        })
        .collect()
}

pub fn draw(frame: &mut Frame, app: &App) {
    if let Some(panel) = &app.panel {
        draw_panel(frame, app, panel);
        return;
    }
    let [input_area, status_area, _rest] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Length(1),
        Constraint::Fill(1),
    ])
    .areas(frame.area());
    draw_input(frame, app, input_area);
    let items = app.popup.visible(&app.composer.text());
    if items.is_empty() {
        draw_status(frame, app, status_area);
    } else {
        // The popup takes the status line's place and the rows of Popup::ROWS below it.
        let area = Rect {
            height: Popup::ROWS as u16,
            ..status_area
        }
        .intersection(frame.area());
        draw_popup(frame, app, &items, area);
    }
}

/// One row per item, from the scroll position; the selected row is reversed.
fn draw_popup(frame: &mut Frame, app: &App, items: &[Item], area: Rect) {
    frame.render_widget(Clear, area);
    let scroll = app.popup.scroll();
    let label_width = items
        .iter()
        .map(|item| item.label.chars().count())
        .max()
        .unwrap_or(0)
        .min(MAX_LABEL_WIDTH);
    for (row, item) in items.iter().skip(scroll).take(Popup::ROWS).enumerate() {
        let row_area = Rect {
            y: area.y + row as u16,
            height: 1,
            ..area
        };
        let style = if scroll + row == app.popup.selected() {
            Style::new().add_modifier(Modifier::REVERSED)
        } else {
            Style::new()
        };
        let text = format!("  {:<width$}   {}", item.label, item.help, width = label_width);
        frame.render_widget(Paragraph::new(text).style(style), row_area);
    }
    // Hints in the last column: rows above and below the window.
    let column = Rect {
        x: area.right().saturating_sub(1),
        width: 1,
        height: 1,
        ..area
    };
    if scroll > 0 {
        frame.render_widget(Paragraph::new("↑"), column);
    }
    if scroll + Popup::ROWS < items.len() {
        let bottom = Rect {
            y: area.y + Popup::ROWS as u16 - 1,
            ..column
        };
        frame.render_widget(Paragraph::new("↓"), bottom);
    }
}

fn draw_input(frame: &mut Frame, app: &App, area: Rect) {
    let block = Block::bordered().border_type(BorderType::Rounded);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let cursor = app.composer.cursor();
    let avail = (inner.width as usize).saturating_sub(PROMPT_WIDTH).max(1);
    // Scroll sideways so that the cursor stays inside the visible part.
    let offset = (cursor + 1).saturating_sub(avail);
    let visible: String = app
        .composer
        .text()
        .chars()
        .skip(offset)
        .take(avail)
        .collect();
    let line = Line::from(vec![
        Span::styled("› ", paint(app.config.colours, Color::Cyan)),
        Span::raw(visible),
    ]);
    frame.render_widget(Paragraph::new(line), inner);

    let column = inner.x as usize + PROMPT_WIDTH + (cursor - offset);
    let last_column = inner.right().saturating_sub(1) as usize;
    frame.set_cursor_position((column.min(last_column) as u16, inner.y));
}

/// The settings panel takes the whole viewport: a box with one row per setting, the selected
/// row reversed, and a hint on its last line.
fn draw_panel(frame: &mut Frame, app: &App, panel: &Panel) {
    let area = frame.area();
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .title(" settings ");
    let inner = block.inner(area);
    frame.render_widget(Clear, area);
    frame.render_widget(block, area);

    let rows: Vec<Row> = panel.rows(&app.config);
    let key_width = rows.iter().map(|row| row.key.chars().count()).max().unwrap_or(0);
    let visible = (inner.height as usize).saturating_sub(1).min(Panel::ROWS);
    for (line, row) in rows.iter().skip(panel.scroll()).take(visible).enumerate() {
        let row_area = Rect {
            y: inner.y + line as u16,
            height: 1,
            ..inner
        };
        let style = if panel.scroll() + line == panel.selected() {
            Style::new().add_modifier(Modifier::REVERSED)
        } else {
            Style::new()
        };
        let text = format!("{:<width$}   {}", row.key, row.value, width = key_width);
        frame.render_widget(Paragraph::new(text).style(style), row_area);
    }
    let hint = Rect {
        y: inner.bottom().saturating_sub(1),
        height: 1,
        ..inner
    };
    frame.render_widget(
        Paragraph::new("↑↓ choose · Enter change · Esc close")
            .style(Style::new().add_modifier(Modifier::DIM)),
        hint,
    );
}

fn draw_status(frame: &mut Frame, app: &App, area: Rect) {
    let value = |key: &str| app.status.get(key).map(String::as_str).unwrap_or("-");
    let mut text = String::new();
    if app.busy && app.config.spinner {
        text.push_str(&format!("{} thinking…   ", SPINNER[app.tick % SPINNER.len()]));
    }
    text.push_str(&format!(
        "{} · {} · {} · listening {} · focus {}",
        value("cast"),
        value("clock"),
        value("profile"),
        value("listening"),
        value("focus"),
    ));
    frame.render_widget(
        Paragraph::new(text).style(Style::new().add_modifier(Modifier::DIM)),
        area,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{Engine, FakeEngine};
    use ratatui::backend::TestBackend;
    use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    use ratatui::Terminal;

    fn entry(kind: Kind, who: &str, text: &str) -> Entry {
        Entry {
            kind,
            who: who.to_string(),
            text: text.to_string(),
        }
    }

    fn line_text(line: &Line) -> String {
        line.spans.iter().map(|span| span.content.as_ref()).collect()
    }

    fn row(terminal: &Terminal<TestBackend>, y: u16) -> String {
        let buffer = terminal.backend().buffer();
        (0..buffer.area.width)
            .map(|x| buffer.cell((x, y)).unwrap().symbol().to_string())
            .collect()
    }

    #[test]
    fn wrap_breaks_at_spaces() {
        assert_eq!(wrap("hello world", 5), ["hello", "world"]);
        assert_eq!(wrap("hello world", 20), ["hello world"]);
        assert_eq!(wrap("a bb ccc", 4), ["a bb", "ccc"]);
        assert_eq!(wrap("abc def", 3), ["abc", "def"]);
    }

    #[test]
    fn wrap_cuts_a_long_word() {
        assert_eq!(wrap("abcdefghij", 4), ["abcd", "efgh", "ij"]);
        assert_eq!(wrap("ab abcdefgh", 4), ["ab", "abcd", "efgh"]);
    }

    #[test]
    fn wrap_counts_polish_letters_as_chars() {
        assert_eq!(wrap("zażółć gęślą", 6), ["zażółć", "gęślą"]);
    }

    #[test]
    fn wrap_never_returns_an_empty_vec() {
        assert_eq!(wrap("", 10), [""]);
        assert_eq!(wrap("abc", 0), ["a", "b", "c"]);
    }

    #[test]
    fn entry_lines_have_their_prefixes() {
        let you = entry_lines(&entry(Kind::You, "", "hello"), 20, true);
        assert_eq!(line_text(&you[0]), "› hello");

        let villager = entry_lines(&entry(Kind::Villager, "Wina", "hi"), 40, true);
        assert_eq!(line_text(&villager[0]), "● Wina   hi");

        let info = entry_lines(&entry(Kind::Info, "", "rebuilt"), 40, true);
        assert_eq!(line_text(&info[0]), "  (rebuilt)");

        let err = entry_lines(&entry(Kind::Err, "", "unknown"), 40, true);
        assert_eq!(line_text(&err[0]), "error: unknown");

        let why = entry_lines(&entry(Kind::Why, "read", "yes"), 40, true);
        assert_eq!(line_text(&why[0]), "  read: yes");
    }

    #[test]
    fn continuation_lines_are_indented() {
        let lines = entry_lines(&entry(Kind::You, "", "abc def"), 6, true);
        assert_eq!(lines.len(), 2);
        assert_eq!(line_text(&lines[0]), "› abc");
        assert_eq!(line_text(&lines[1]), "  def");

        let lines = entry_lines(&entry(Kind::Villager, "Wina", "abc def"), 14, true);
        assert_eq!(line_text(&lines[0]), "● Wina   abc");
        assert_eq!(line_text(&lines[1]), "         def");
    }

    #[test]
    fn with_colours_off_no_span_has_a_foreground_colour() {
        let kinds = [Kind::You, Kind::Villager, Kind::Info, Kind::Err, Kind::Why];
        for kind in kinds {
            for line in entry_lines(&entry(kind, "Wina", "text"), 40, false) {
                assert!(line.spans.iter().all(|span| span.style.fg.is_none()));
            }
        }
        let coloured = entry_lines(&entry(Kind::Err, "", "text"), 40, true);
        assert_eq!(coloured[0].spans[0].style.fg, Some(Color::Red));
    }

    #[test]
    fn draw_shows_the_settings_panel_over_the_whole_viewport() {
        let mut terminal = Terminal::new(TestBackend::new(60, 12)).unwrap();
        let mut app = App::new();
        let events = FakeEngine::new().send("/settings").unwrap();
        app.on_settings(&events);
        terminal.draw(|frame| draw(frame, &app)).unwrap();

        assert!(row(&terminal, 0).starts_with("╭ settings "));
        assert!(row(&terminal, 1).starts_with("│seed"));
        assert!(row(&terminal, 2).contains("profile"));
        assert!(row(&terminal, 8).contains("why line"));
        assert!(row(&terminal, 10).contains("↑↓ choose · Enter change · Esc close"));
        assert!(row(&terminal, 11).starts_with('╰'));

        let buffer = terminal.backend().buffer();
        assert!(buffer.cell((1, 1)).unwrap().modifier.contains(Modifier::REVERSED));
        assert!(!buffer.cell((1, 2)).unwrap().modifier.contains(Modifier::REVERSED));
    }

    #[test]
    fn the_panel_scrolls_when_the_rows_do_not_fit() {
        let mut terminal = Terminal::new(TestBackend::new(60, 12)).unwrap();
        let mut app = App::new();
        let events = FakeEngine::new().send("/settings").unwrap();
        app.on_settings(&events);
        for _ in 0..9 {
            app.on_key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
        }
        terminal.draw(|frame| draw(frame, &app)).unwrap();
        // Ten rows, nine visible: the window starts at the second row, and the last row
        // (spinner) is on the last visible line.
        assert!(row(&terminal, 1).contains("profile"));
        assert!(row(&terminal, 9).contains("spinner"));
    }

    #[test]
    fn villagers_have_a_stable_colour_that_is_not_cyan() {
        assert_eq!(villager_colour("Wina"), villager_colour("Wina"));
        for name in ["Wina", "Baker", "Smith", "Anna", "Zofia"] {
            assert_ne!(villager_colour(name), Color::Cyan);
        }
    }

    #[test]
    fn draw_shows_the_input_status_and_cursor() {
        let mut terminal = Terminal::new(TestBackend::new(60, 12)).unwrap();
        let mut app = App::new();
        app.composer.set("zażółć");
        for (key, value) in [
            ("cast", "Wina"),
            ("clock", "10:00"),
            ("profile", "full"),
            ("listening", "on"),
            ("focus", "on"),
        ] {
            app.status.insert(key.to_string(), value.to_string());
        }
        terminal.draw(|frame| draw(frame, &app)).unwrap();

        let border = format!("╭{}╮", "─".repeat(58));
        assert_eq!(row(&terminal, 0), format!("{:<60}", border));
        let input_row = format!("│› zażółć{}│", " ".repeat(50));
        assert_eq!(row(&terminal, 1), input_row);
        assert_eq!(
            row(&terminal, 3).trim_end(),
            "Wina · 10:00 · full · listening on · focus on"
        );
        terminal.backend_mut().assert_cursor_position((9, 1));
    }

    fn app_with_commands() -> App {
        let mut app = App::new();
        let events = FakeEngine::new().send("/help").unwrap();
        app.popup.set_commands(&events);
        app
    }

    #[test]
    fn draw_shows_the_popup_in_place_of_the_status_and_reverses_the_selected_row() {
        let mut terminal = Terminal::new(TestBackend::new(60, 12)).unwrap();
        let mut app = app_with_commands();
        app.composer.set("/wh");
        terminal.draw(|frame| draw(frame, &app)).unwrap();

        // The first row of "/wh" is /whisper, which takes text.
        assert_eq!(row(&terminal, 3).trim_end(), "  /whisper TEXT   whisper TEXT");
        assert!(row(&terminal, 4).starts_with("  /who"));
        assert!(!row(&terminal, 3).contains("listening"));
        let buffer = terminal.backend().buffer();
        assert!(buffer.cell((0, 3)).unwrap().modifier.contains(Modifier::REVERSED));
        assert!(buffer.cell((59, 3)).unwrap().modifier.contains(Modifier::REVERSED));
        assert!(!buffer.cell((0, 4)).unwrap().modifier.contains(Modifier::REVERSED));
    }

    #[test]
    fn draw_shows_scroll_hints_when_the_list_is_longer_than_the_popup() {
        let mut terminal = Terminal::new(TestBackend::new(60, 12)).unwrap();
        let mut app = app_with_commands();
        app.composer.set("/");
        terminal.draw(|frame| draw(frame, &app)).unwrap();
        assert!(row(&terminal, 10).ends_with('↓'));
        assert!(!row(&terminal, 3).ends_with('↑'));

        app.popup.move_by(9, "/");
        terminal.draw(|frame| draw(frame, &app)).unwrap();
        assert!(row(&terminal, 3).ends_with('↑'));
        assert!(row(&terminal, 10).ends_with('↓'));
    }

    #[test]
    fn the_status_line_begins_with_a_turning_spinner_while_the_engine_works() {
        let mut terminal = Terminal::new(TestBackend::new(60, 12)).unwrap();
        let mut app = App::new();
        app.busy = true;
        app.tick = 1;
        terminal.draw(|frame| draw(frame, &app)).unwrap();
        assert!(row(&terminal, 3).starts_with("⠙ thinking…"));

        app.busy = false;
        terminal.draw(|frame| draw(frame, &app)).unwrap();
        assert!(!row(&terminal, 3).contains("thinking"));
    }

    #[test]
    fn with_the_spinner_off_the_status_line_says_nothing_of_the_engine() {
        let mut terminal = Terminal::new(TestBackend::new(60, 12)).unwrap();
        let mut app = App::new();
        app.busy = true;
        app.config.spinner = false;
        terminal.draw(|frame| draw(frame, &app)).unwrap();
        assert!(!row(&terminal, 3).contains("thinking"));
    }

    #[test]
    fn draw_scrolls_a_long_input_so_the_cursor_stays_visible() {
        let mut terminal = Terminal::new(TestBackend::new(20, 12)).unwrap();
        let mut app = App::new();
        app.composer.set("0123456789abcdefghijklmnopqrst");
        terminal.draw(|frame| draw(frame, &app)).unwrap();

        assert_eq!(row(&terminal, 1), "│› fghijklmnopqrst │");
        terminal.backend_mut().assert_cursor_position((18, 1));
    }
}
