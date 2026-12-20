//! The state of the screen, without the terminal: what a key or an engine event does.

use std::collections::BTreeMap;

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::composer::Composer;
use crate::config::Config;
use crate::popup::{Popup, VALUE_COMMANDS};
use crate::protocol::Event;
use crate::settings::{toggle_screen_row, Outcome, Panel};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    You,
    Villager,
    Info,
    Err,
    Why,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub kind: Kind,
    pub who: String,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    Print(Entry),
    Send(String),
    /// The text became `/NAME ` for a command with values: the screen asks the engine for them.
    Choices(String),
    /// Asks the engine for `/settings` and opens the panel with its answer.
    Settings,
    /// Asks the engine for `/help` and prints the commands.
    Help,
    /// Asks the engine for `/why` after a line said, and prints it compactly.
    Why,
    /// Writes `talk.conf`.
    SaveConfig(Config),
    Clear,
    Restart,
    Quit,
}

/// What an answer of the engine is for: the request it answers, in the order they were sent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ask {
    /// The first block, on start.
    Hello,
    /// `/help` on start: only the popup's commands and the status are kept.
    Commands,
    /// A line said to the villagers.
    Line,
    Settings,
    Help,
    Why,
    /// `/choices NAME` for the popup.
    Choices(String),
}

pub struct App {
    pub composer: Composer,
    pub status: BTreeMap<String, String>,
    pub popup: Popup,
    pub config: Config,
    /// The settings panel, while it is open; it takes every key.
    pub panel: Option<Panel>,
    /// True while a request to the engine waits for its answer.
    pub busy: bool,
    /// Counts the poll ticks; the spinner turns with it.
    pub tick: usize,
}

impl App {
    pub fn new() -> Self {
        App {
            composer: Composer::new(),
            status: BTreeMap::new(),
            popup: Popup::new(),
            config: Config::default(),
            panel: None,
            busy: false,
            tick: 0,
        }
    }

    /// The answer to a request: what it asks the screen to show or to change.
    pub fn on_answer(&mut self, ask: Ask, answer: Result<Vec<Event>, String>) -> Vec<Action> {
        let events = match answer {
            Ok(events) => events,
            Err(msg) => return vec![error_line(msg)],
        };
        match ask {
            Ask::Hello | Ask::Line => self.on_events(&events),
            Ask::Commands => {
                self.popup.set_commands(&events);
                self.on_events(&events);
                Vec::new()
            }
            Ask::Settings => self.on_settings(&events),
            Ask::Help => {
                self.popup.set_commands(&events);
                self.on_help(&events)
            }
            Ask::Why => self.on_why(&events),
            Ask::Choices(name) => {
                self.popup.set_choices(&name, &events);
                self.on_events(&events);
                Vec::new()
            }
        }
    }

    pub fn on_key(&mut self, key: KeyEvent) -> Vec<Action> {
        if key.kind == KeyEventKind::Release {
            return Vec::new();
        }
        if self.panel.is_some() {
            // Ctrl+C closes the panel; the other keys are for the panel alone.
            if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
                self.panel = None;
                return Vec::new();
            }
            return self.on_panel_key(key.code);
        }
        let before = self.composer.text();
        let mut actions = self.handle_key(key);
        self.after_edit(&before, &mut actions);
        actions
    }

    /// Pasted text; returns what the change of the box asks for (see `Action::Choices`).
    pub fn on_paste(&mut self, s: &str) -> Vec<Action> {
        let before = self.composer.text();
        self.composer.insert_str(s);
        let mut actions = Vec::new();
        self.after_edit(&before, &mut actions);
        actions
    }

    /// When the text of the box changed: the popup starts again, and a command with values
    /// asks for them once, when its space is typed.
    fn after_edit(&mut self, before: &str, actions: &mut Vec<Action>) {
        let after = self.composer.text();
        if after == before {
            return;
        }
        self.popup.text_changed();
        if let Some(name) = command_with_values(&after) {
            if command_with_values(before).as_deref() != Some(name.as_str()) {
                actions.push(Action::Choices(name));
            }
        }
    }

    fn handle_key(&mut self, key: KeyEvent) -> Vec<Action> {
        let text = self.composer.text();
        if !self.popup.visible(&text).is_empty() {
            match key.code {
                KeyCode::Up => {
                    self.popup.move_by(-1, &text);
                    return Vec::new();
                }
                KeyCode::Down => {
                    self.popup.move_by(1, &text);
                    return Vec::new();
                }
                KeyCode::Tab => {
                    self.complete();
                    return Vec::new();
                }
                KeyCode::Enter => return self.choose(),
                KeyCode::Esc => {
                    self.popup.dismiss(&text);
                    return Vec::new();
                }
                _ => {}
            }
        }
        let control = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        match key.code {
            // Control alone is a shortcut; Control with Alt is AltGr, which types text on Windows.
            KeyCode::Char(c) if control && !alt => self.on_shortcut(c),
            KeyCode::Char(c) => {
                self.composer.insert(c);
                Vec::new()
            }
            KeyCode::Enter => self.on_enter(),
            KeyCode::Esc => {
                self.composer.set("");
                Vec::new()
            }
            KeyCode::Left => {
                self.composer.left();
                Vec::new()
            }
            KeyCode::Right => {
                self.composer.right();
                Vec::new()
            }
            KeyCode::Home => {
                self.composer.home();
                Vec::new()
            }
            KeyCode::End => {
                self.composer.end();
                Vec::new()
            }
            KeyCode::Backspace => {
                self.composer.backspace();
                Vec::new()
            }
            KeyCode::Delete => {
                self.composer.delete();
                Vec::new()
            }
            KeyCode::Up => {
                self.composer.older();
                Vec::new()
            }
            KeyCode::Down => {
                self.composer.newer();
                Vec::new()
            }
            _ => Vec::new(),
        }
    }

    /// Stores the status and turns what the villagers and the engine say into lines.
    pub fn on_events(&mut self, events: &[Event]) -> Vec<Action> {
        let mut actions = Vec::new();
        for event in events {
            let entry = match event {
                Event::Status { key, value } => {
                    self.status.insert(key.clone(), value.clone());
                    continue;
                }
                Event::Say { who, text } => Entry {
                    kind: Kind::Villager,
                    who: who.clone(),
                    text: text.clone(),
                },
                Event::Info(text) => Entry {
                    kind: Kind::Info,
                    who: String::new(),
                    text: text.clone(),
                },
                Event::Err(text) => Entry {
                    kind: Kind::Err,
                    who: String::new(),
                    text: text.clone(),
                },
                Event::Why { key, value } => Entry {
                    kind: Kind::Why,
                    who: key.clone(),
                    text: value.clone(),
                },
                // Hello, done and the lists are not lines of the talk.
                _ => continue,
            };
            actions.push(Action::Print(entry));
        }
        actions
    }

    fn on_shortcut(&mut self, c: char) -> Vec<Action> {
        match c {
            'c' => {
                if self.composer.text().is_empty() {
                    vec![Action::Quit]
                } else {
                    self.composer.set("");
                    Vec::new()
                }
            }
            'd' if self.composer.text().is_empty() => vec![Action::Quit],
            _ => Vec::new(),
        }
    }

    fn on_enter(&mut self) -> Vec<Action> {
        let line = self.composer.text();
        if line.is_empty() {
            return Vec::new();
        }
        match line.trim() {
            "/quit" => {
                self.composer.take();
                vec![Action::Quit]
            }
            "/clear" => {
                self.composer.take();
                vec![Action::Clear]
            }
            "/restart" => {
                self.composer.take();
                vec![Action::Restart]
            }
            "/help" | "/settings" => {
                let command = self.composer.take();
                let action = if command.trim() == "/help" {
                    Action::Help
                } else {
                    Action::Settings
                };
                vec![said(command), action]
            }
            _ => {
                let line = self.composer.take();
                let mut actions = vec![said(line.clone()), Action::Send(line.clone())];
                if self.config.why && !line.starts_with('/') {
                    actions.push(Action::Why);
                }
                actions
            }
        }
    }

    /// Keys while the panel is open: the panel decides, and the app does what it asks.
    fn on_panel_key(&mut self, code: KeyCode) -> Vec<Action> {
        let config = self.config;
        let Some(panel) = self.panel.as_mut() else {
            return Vec::new();
        };
        match panel.on_key(code, &config) {
            Outcome::Nothing => Vec::new(),
            Outcome::Close => {
                self.panel = None;
                Vec::new()
            }
            // A change echoes nothing as a line said; the panel is refreshed from the answer.
            Outcome::Send(line) => vec![Action::Send(line), Action::Settings],
            Outcome::Screen(key) => {
                toggle_screen_row(&mut self.config, &key);
                vec![Action::SaveConfig(self.config)]
            }
            Outcome::Type(text) => {
                self.panel = None;
                let before = self.composer.text();
                self.composer.set(&text);
                let mut actions = Vec::new();
                self.after_edit(&before, &mut actions);
                actions
            }
        }
    }

    /// The answer to `/settings`: the panel opens, or is refreshed; Info and Err are printed.
    pub fn on_settings(&mut self, events: &[Event]) -> Vec<Action> {
        match self.panel.as_mut() {
            Some(panel) => panel.refresh(events),
            None => self.panel = Some(Panel::new(events)),
        }
        self.on_events(events)
    }

    /// The answer to `/help`: each command as an info line, then the screen's own commands.
    pub fn on_help(&mut self, events: &[Event]) -> Vec<Action> {
        let mut actions: Vec<Action> = events
            .iter()
            .filter_map(|event| match event {
                Event::Cmd { name, args, help } => {
                    let usage = if args.is_empty() {
                        name.clone()
                    } else {
                        format!("{name} {args}")
                    };
                    Some(info(format!("{usage}  {help}")))
                }
                _ => None,
            })
            .collect();
        actions.push(info("/clear  clear the screen and the scrollback".to_string()));
        actions.push(info("/restart  open a fresh engine session".to_string()));
        actions.push(info("/quit  leave the talk".to_string()));
        self.on_events(events);
        actions
    }

    /// The answer to `/why`, after a line said: one line of the reasons and one of the reply.
    pub fn on_why(&mut self, events: &[Event]) -> Vec<Action> {
        let value = |wanted: &str| {
            events
                .iter()
                .find_map(|event| match event {
                    Event::Why { key, value } if key == wanted => Some(value.as_str()),
                    _ => None,
                })
                .unwrap_or("-")
                .to_string()
        };
        let reasons = format!(
            "read {} · kept {} · listening {} · focus {}{}",
            value("read"),
            value("kept"),
            value("listening"),
            value("focus"),
            crate::why_view::extras(events),
        );
        let reply = value("reply");
        self.on_events(events);
        vec![
            Action::Print(Entry {
                kind: Kind::Why,
                who: "why".to_string(),
                text: reasons,
            }),
            Action::Print(Entry {
                kind: Kind::Why,
                who: "reply".to_string(),
                text: reply,
            }),
        ]
    }

    /// Tab: the chosen row goes into the box.
    fn complete(&mut self) {
        let text = self.composer.text();
        if let Some(item) = self.popup.selected_item(&text) {
            self.composer.set(&item.insert);
        }
    }

    /// Enter on an open popup: a row that takes arguments (or a value ending in `=`) is
    /// completed; any other row goes into the box and runs.
    fn choose(&mut self) -> Vec<Action> {
        let text = self.composer.text();
        let Some(item) = self.popup.selected_item(&text) else {
            return Vec::new();
        };
        self.composer.set(&item.insert);
        if item.insert.ends_with(' ') || item.insert.ends_with('=') {
            return Vec::new();
        }
        self.on_enter()
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

/// The line the player said, printed above the answer.
fn said(text: String) -> Action {
    Action::Print(Entry {
        kind: Kind::You,
        who: String::new(),
        text,
    })
}

fn info(text: String) -> Action {
    Action::Print(Entry {
        kind: Kind::Info,
        who: String::new(),
        text,
    })
}

/// An error of the engine, printed as a red line.
pub fn error_line(text: String) -> Action {
    Action::Print(Entry {
        kind: Kind::Err,
        who: String::new(),
        text,
    })
}

/// The command (without slash, lower case) when `text` is `/NAME ` or more, for a command
/// whose arguments are values.
fn command_with_values(text: &str) -> Option<String> {
    let rest = text.strip_prefix('/')?;
    let (name, _) = rest.split_once(' ')?;
    let name = name.to_ascii_lowercase();
    VALUE_COMMANDS.contains(&name.as_str()).then_some(name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{Engine, FakeEngine};

    fn press(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
        KeyEvent::new(code, modifiers)
    }

    fn type_text(app: &mut App, text: &str) {
        for c in text.chars() {
            app.on_key(press(KeyCode::Char(c), KeyModifiers::NONE));
        }
    }

    #[test]
    fn typing_fills_the_box() {
        let mut app = App::new();
        type_text(&mut app, "ąż");
        assert_eq!(app.composer.text(), "ąż");
        assert_eq!(app.composer.cursor(), 2);
    }

    #[test]
    fn release_events_are_ignored() {
        let mut app = App::new();
        let release = KeyEvent::new_with_kind(
            KeyCode::Char('a'),
            KeyModifiers::NONE,
            KeyEventKind::Release,
        );
        assert!(app.on_key(release).is_empty());
        assert_eq!(app.composer.text(), "");
    }

    #[test]
    fn altgr_letters_are_text() {
        let mut app = App::new();
        let altgr = KeyModifiers::CONTROL | KeyModifiers::ALT;
        assert!(app.on_key(press(KeyCode::Char('ę'), altgr)).is_empty());
        assert_eq!(app.composer.text(), "ę");
    }

    #[test]
    fn control_alone_is_a_shortcut_not_text() {
        let mut app = App::new();
        assert!(app.on_key(press(KeyCode::Char('a'), KeyModifiers::CONTROL)).is_empty());
        assert_eq!(app.composer.text(), "");
    }

    #[test]
    fn enter_on_an_empty_box_does_nothing() {
        let mut app = App::new();
        assert!(app.on_key(press(KeyCode::Enter, KeyModifiers::NONE)).is_empty());
    }

    #[test]
    fn enter_prints_the_line_and_sends_it() {
        let mut app = App::new();
        type_text(&mut app, "dzień dobry");
        let actions = app.on_key(press(KeyCode::Enter, KeyModifiers::NONE));
        assert_eq!(
            actions,
            vec![
                Action::Print(Entry {
                    kind: Kind::You,
                    who: String::new(),
                    text: "dzień dobry".to_string(),
                }),
                Action::Send("dzień dobry".to_string()),
            ]
        );
        assert_eq!(app.composer.text(), "");
    }

    #[test]
    fn quit_and_clear_are_screen_commands() {
        let mut app = App::new();
        type_text(&mut app, "/quit");
        assert_eq!(app.on_key(press(KeyCode::Enter, KeyModifiers::NONE)), vec![Action::Quit]);

        type_text(&mut app, "/clear");
        assert_eq!(app.on_key(press(KeyCode::Enter, KeyModifiers::NONE)), vec![Action::Clear]);
    }

    #[test]
    fn ctrl_c_empties_a_box_then_quits() {
        let mut app = App::new();
        type_text(&mut app, "abc");
        let ctrl_c = press(KeyCode::Char('c'), KeyModifiers::CONTROL);
        assert!(app.on_key(ctrl_c).is_empty());
        assert_eq!(app.composer.text(), "");
        assert_eq!(app.on_key(ctrl_c), vec![Action::Quit]);
    }

    #[test]
    fn ctrl_d_quits_only_on_an_empty_box() {
        let mut app = App::new();
        let ctrl_d = press(KeyCode::Char('d'), KeyModifiers::CONTROL);
        type_text(&mut app, "x");
        assert!(app.on_key(ctrl_d).is_empty());
        app.composer.set("");
        assert_eq!(app.on_key(ctrl_d), vec![Action::Quit]);
    }

    #[test]
    fn editing_keys_move_and_delete() {
        let mut app = App::new();
        type_text(&mut app, "abc");
        app.on_key(press(KeyCode::Left, KeyModifiers::NONE));
        app.on_key(press(KeyCode::Backspace, KeyModifiers::NONE));
        assert_eq!(app.composer.text(), "ac");
        app.on_key(press(KeyCode::Home, KeyModifiers::NONE));
        app.on_key(press(KeyCode::Delete, KeyModifiers::NONE));
        assert_eq!(app.composer.text(), "c");
        app.on_key(press(KeyCode::Right, KeyModifiers::NONE));
        app.on_key(press(KeyCode::End, KeyModifiers::NONE));
        assert_eq!(app.composer.cursor(), 1);
    }

    #[test]
    fn up_and_down_walk_the_history() {
        let mut app = App::new();
        type_text(&mut app, "one");
        app.on_key(press(KeyCode::Enter, KeyModifiers::NONE));
        type_text(&mut app, "two");
        app.on_key(press(KeyCode::Enter, KeyModifiers::NONE));
        type_text(&mut app, "dr");

        app.on_key(press(KeyCode::Up, KeyModifiers::NONE));
        assert_eq!(app.composer.text(), "two");
        app.on_key(press(KeyCode::Up, KeyModifiers::NONE));
        assert_eq!(app.composer.text(), "one");
        app.on_key(press(KeyCode::Down, KeyModifiers::NONE));
        app.on_key(press(KeyCode::Down, KeyModifiers::NONE));
        assert_eq!(app.composer.text(), "dr");
    }

    #[test]
    fn paste_goes_into_the_box_with_line_breaks_as_spaces() {
        let mut app = App::new();
        app.on_paste("ż\nó");
        assert_eq!(app.composer.text(), "ż ó");
    }

    #[test]
    fn status_is_stored_and_lines_are_printed() {
        let mut app = App::new();
        let events = vec![
            Event::Hello(1),
            Event::Status {
                key: "clock".to_string(),
                value: "10:00".to_string(),
            },
            Event::Say {
                who: "Wina".to_string(),
                text: "You said: hi".to_string(),
            },
            Event::Info("rebuilt".to_string()),
            Event::Err("unknown command /x".to_string()),
            Event::Why {
                key: "read".to_string(),
                value: "yes".to_string(),
            },
            Event::Done,
        ];
        let actions = app.on_events(&events);
        assert_eq!(app.status.get("clock").map(String::as_str), Some("10:00"));
        assert_eq!(
            actions,
            vec![
                Action::Print(Entry {
                    kind: Kind::Villager,
                    who: "Wina".to_string(),
                    text: "You said: hi".to_string(),
                }),
                Action::Print(Entry {
                    kind: Kind::Info,
                    who: String::new(),
                    text: "rebuilt".to_string(),
                }),
                Action::Print(Entry {
                    kind: Kind::Err,
                    who: String::new(),
                    text: "unknown command /x".to_string(),
                }),
                Action::Print(Entry {
                    kind: Kind::Why,
                    who: "read".to_string(),
                    text: "yes".to_string(),
                }),
            ]
        );
    }

    #[test]
    fn ctrl_c_closes_the_panel_and_does_not_quit() {
        let mut app = app_with_panel();
        let actions = app.on_key(press(KeyCode::Char('c'), KeyModifiers::CONTROL));
        assert!(actions.is_empty());
        assert!(app.panel.is_none());
        // With the panel closed, Ctrl+C on an empty box quits as before.
        assert_eq!(
            app.on_key(press(KeyCode::Char('c'), KeyModifiers::CONTROL)),
            vec![Action::Quit]
        );
    }

    #[test]
    fn a_failed_answer_is_a_red_line() {
        let mut app = App::new();
        assert_eq!(
            app.on_answer(Ask::Line, Err("the engine stopped".to_string())),
            vec![Action::Print(Entry {
                kind: Kind::Err,
                who: String::new(),
                text: "the engine stopped".to_string(),
            })]
        );
    }

    #[test]
    fn the_start_answers_keep_the_status_and_print_nothing_of_help() {
        let mut app = App::new();
        let hello = FakeEngine::new().hello().unwrap();
        let printed = app.on_answer(Ask::Hello, Ok(hello));
        assert!(printed.is_empty());
        assert_eq!(app.status.get("cast").map(String::as_str), Some("Wina"));

        let help = FakeEngine::new().send("/help").unwrap();
        assert!(app.on_answer(Ask::Commands, Ok(help)).is_empty());
        app.composer.set("/cl");
        assert_eq!(app.popup.visible("/cl").len(), 1);
    }

    #[test]
    fn a_choices_answer_fills_the_popup_and_prints_nothing() {
        let mut app = app_with_popup();
        let answer = FakeEngine::new().send("/choices cast").unwrap();
        assert!(app.on_answer(Ask::Choices("cast".to_string()), Ok(answer)).is_empty());
        assert_eq!(app.popup.visible("/cast ").len(), 2);
    }

    #[test]
    fn a_line_answer_prints_what_the_villagers_say() {
        let mut app = App::new();
        let answer = FakeEngine::new().send("hi").unwrap();
        let printed = app.on_answer(Ask::Line, Ok(answer));
        assert_eq!(
            printed[0],
            Action::Print(Entry {
                kind: Kind::Villager,
                who: "Wina".to_string(),
                text: "You said: hi".to_string(),
            })
        );
    }

    fn settings_answer() -> Vec<Event> {
        FakeEngine::new().send("/settings").unwrap()
    }

    fn app_with_panel() -> App {
        let mut app = App::new();
        let events = settings_answer();
        app.on_settings(&events);
        app
    }

    #[test]
    fn settings_typed_is_echoed_and_asks_for_the_panel() {
        let mut app = app_with_popup();
        type_text(&mut app, "/settings");
        assert_eq!(
            enter(&mut app),
            vec![
                Action::Print(Entry {
                    kind: Kind::You,
                    who: String::new(),
                    text: "/settings".to_string(),
                }),
                Action::Settings,
            ]
        );
    }

    #[test]
    fn the_settings_answer_opens_the_panel_and_prints_only_info_and_errors() {
        let mut app = App::new();
        let mut events = settings_answer();
        events.push(Event::Info("note".to_string()));
        let actions = app.on_settings(&events);
        assert!(app.panel.is_some());
        assert_eq!(
            actions,
            vec![Action::Print(Entry {
                kind: Kind::Info,
                who: String::new(),
                text: "note".to_string(),
            })]
        );
    }

    #[test]
    fn the_panel_takes_every_key_but_esc_and_the_arrows() {
        let mut app = app_with_panel();
        assert!(app.on_key(press(KeyCode::Char('a'), KeyModifiers::NONE)).is_empty());
        assert_eq!(app.composer.text(), "");
        assert!(app.panel.is_some());

        app.on_key(press(KeyCode::Esc, KeyModifiers::NONE));
        assert!(app.panel.is_none());
    }

    #[test]
    fn enter_on_a_seed_row_closes_the_panel_and_types_its_command() {
        let mut app = app_with_panel();
        assert!(app.on_key(press(KeyCode::Enter, KeyModifiers::NONE)).is_empty());
        assert!(app.panel.is_none());
        assert_eq!(app.composer.text(), "/seed ");
    }

    #[test]
    fn enter_on_an_engine_choice_sends_it_without_an_echo_and_asks_again() {
        let mut app = app_with_panel();
        app.on_key(press(KeyCode::Down, KeyModifiers::NONE));
        assert_eq!(
            app.on_key(press(KeyCode::Enter, KeyModifiers::NONE)),
            vec![
                Action::Send("/profile dev".to_string()),
                Action::Settings,
            ]
        );
        assert!(app.panel.is_some());
    }

    #[test]
    fn enter_on_a_screen_row_changes_the_config_and_saves_it() {
        let mut app = app_with_panel();
        for _ in 0..7 {
            app.on_key(press(KeyCode::Down, KeyModifiers::NONE));
        }
        let actions = app.on_key(press(KeyCode::Enter, KeyModifiers::NONE));
        assert!(app.config.why);
        assert_eq!(actions, vec![Action::SaveConfig(app.config)]);
        assert!(app.panel.is_some());
    }

    #[test]
    fn a_said_line_asks_for_why_only_when_why_is_on() {
        let mut app = App::new();
        type_text(&mut app, "hello");
        let off = enter(&mut app);
        assert!(!off.contains(&Action::Why));

        app.config.why = true;
        type_text(&mut app, "hello");
        let on = enter(&mut app);
        assert_eq!(on.last(), Some(&Action::Why));
        assert_eq!(on[1], Action::Send("hello".to_string()));
    }

    #[test]
    fn commands_do_not_ask_for_why() {
        let mut app = App::new();
        app.config.why = true;
        type_text(&mut app, "/who");
        assert!(!enter(&mut app).contains(&Action::Why));
    }

    #[test]
    fn the_why_answer_is_two_compact_lines() {
        let mut app = App::new();
        let events = FakeEngine::new().send("/why").unwrap();
        let actions = app.on_why(&events);
        assert_eq!(
            actions,
            vec![
                Action::Print(Entry {
                    kind: Kind::Why,
                    who: "why".to_string(),
                    text: "read yes · kept yes · listening calm · focus Wina".to_string(),
                }),
                Action::Print(Entry {
                    kind: Kind::Why,
                    who: "reply".to_string(),
                    text: "turn 0".to_string(),
                }),
            ]
        );
    }

    #[test]
    fn help_typed_prints_each_command_as_an_info_line() {
        let mut app = App::new();
        type_text(&mut app, "/help");
        let actions = enter(&mut app);
        assert_eq!(actions[1], Action::Help);

        let events = FakeEngine::new().send("/help").unwrap();
        let lines = app.on_help(&events);
        let texts: Vec<String> = lines
            .iter()
            .filter_map(|action| match action {
                Action::Print(Entry {
                    kind: Kind::Info,
                    text,
                    ..
                }) => Some(text.clone()),
                _ => None,
            })
            .collect();
        assert!(texts.contains(&"/to NAME TEXT  say TEXT to a person of the cast".to_string()));
        assert!(texts.contains(&"/settings  lists the settings".to_string()));
        assert_eq!(texts[texts.len() - 3], "/clear  clear the screen and the scrollback");
        assert_eq!(texts[texts.len() - 2], "/restart  open a fresh engine session");
        assert_eq!(texts[texts.len() - 1], "/quit  leave the talk");
    }

    fn app_with_popup() -> App {
        let mut app = App::new();
        let events = FakeEngine::new().send("/help").unwrap();
        app.popup.set_commands(&events);
        app
    }

    fn enter(app: &mut App) -> Vec<Action> {
        app.on_key(press(KeyCode::Enter, KeyModifiers::NONE))
    }

    fn tab(app: &mut App) -> Vec<Action> {
        app.on_key(press(KeyCode::Tab, KeyModifiers::NONE))
    }

    #[test]
    fn a_slash_opens_the_popup_and_a_letter_filters_it() {
        let mut app = app_with_popup();
        type_text(&mut app, "/");
        assert!(!app.popup.visible(&app.composer.text()).is_empty());
        type_text(&mut app, "wh");
        assert_eq!(app.popup.visible(&app.composer.text()).len(), 3);
    }

    #[test]
    fn up_and_down_move_the_popup_selection_not_the_history() {
        let mut app = app_with_popup();
        type_text(&mut app, "one");
        enter(&mut app);
        type_text(&mut app, "/");
        assert!(app.on_key(press(KeyCode::Up, KeyModifiers::NONE)).is_empty());
        assert_eq!(app.composer.text(), "/");
        assert_eq!(app.popup.selected(), app.popup.visible("/").len() - 1);
        app.on_key(press(KeyCode::Down, KeyModifiers::NONE));
        assert_eq!(app.popup.selected(), 0);
    }

    #[test]
    fn tab_puts_the_chosen_command_in_the_box() {
        let mut app = app_with_popup();
        type_text(&mut app, "/to");
        tab(&mut app);
        assert_eq!(app.composer.text(), "/to ");
        assert_eq!(app.popup.visible("/to ").len(), 0);

        let mut app = app_with_popup();
        type_text(&mut app, "/who");
        tab(&mut app);
        assert_eq!(app.composer.text(), "/who");
    }

    #[test]
    fn enter_runs_a_command_without_arguments() {
        let mut app = app_with_popup();
        type_text(&mut app, "/who");
        assert_eq!(
            enter(&mut app),
            vec![
                Action::Print(Entry {
                    kind: Kind::You,
                    who: String::new(),
                    text: "/who".to_string(),
                }),
                Action::Send("/who".to_string()),
            ]
        );
    }

    #[test]
    fn enter_on_a_command_with_arguments_completes_it() {
        let mut app = app_with_popup();
        type_text(&mut app, "/to");
        assert_eq!(enter(&mut app), vec![Action::Choices("to".to_string())]);
        assert_eq!(app.composer.text(), "/to ");
    }

    #[test]
    fn typing_the_space_asks_once_for_the_values() {
        let mut app = app_with_popup();
        type_text(&mut app, "/cast");
        let actions = app.on_key(press(KeyCode::Char(' '), KeyModifiers::NONE));
        assert_eq!(actions, vec![Action::Choices("cast".to_string())]);
        let actions = app.on_key(press(KeyCode::Char('b'), KeyModifiers::NONE));
        assert!(actions.is_empty());
    }

    #[test]
    fn tab_on_a_command_with_values_asks_for_them() {
        let mut app = app_with_popup();
        type_text(&mut app, "/c");
        // The first row that starts with "c" is /cast, which takes a value.
        assert_eq!(tab(&mut app), vec![Action::Choices("cast".to_string())]);
        assert_eq!(app.composer.text(), "/cast ");
    }

    #[test]
    fn enter_on_a_value_runs_the_line() {
        let mut app = app_with_popup();
        let choices = FakeEngine::new().send("/choices cast").unwrap();
        app.popup.set_choices("cast", &choices);
        type_text(&mut app, "/cast ");
        assert_eq!(
            enter(&mut app),
            vec![
                Action::Print(Entry {
                    kind: Kind::You,
                    who: String::new(),
                    text: "/cast keeper".to_string(),
                }),
                Action::Send("/cast keeper".to_string()),
            ]
        );
    }

    #[test]
    fn enter_on_a_value_ending_in_equals_only_completes_it() {
        let mut app = app_with_popup();
        let choices = FakeEngine::new().send("/choices trait").unwrap();
        app.popup.set_choices("trait", &choices);
        type_text(&mut app, "/trait ");
        assert!(enter(&mut app).is_empty());
        assert_eq!(app.composer.text(), "/trait warmth=");
    }

    #[test]
    fn esc_closes_the_popup_then_empties_the_box() {
        let mut app = app_with_popup();
        type_text(&mut app, "/wh");
        assert!(app.on_key(press(KeyCode::Esc, KeyModifiers::NONE)).is_empty());
        assert!(app.popup.visible(&app.composer.text()).is_empty());
        assert_eq!(app.composer.text(), "/wh");

        app.on_key(press(KeyCode::Esc, KeyModifiers::NONE));
        assert_eq!(app.composer.text(), "");
    }

    #[test]
    fn typing_after_esc_reopens_the_popup() {
        let mut app = app_with_popup();
        type_text(&mut app, "/wh");
        app.on_key(press(KeyCode::Esc, KeyModifiers::NONE));
        type_text(&mut app, "o");
        assert_eq!(app.popup.visible(&app.composer.text()).len(), 1);
    }

    #[test]
    fn enter_with_a_closed_popup_runs_the_typed_line() {
        let mut app = App::new();
        type_text(&mut app, "/who");
        assert_eq!(
            enter(&mut app),
            vec![
                Action::Print(Entry {
                    kind: Kind::You,
                    who: String::new(),
                    text: "/who".to_string(),
                }),
                Action::Send("/who".to_string()),
            ]
        );
    }
}
