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
mod tests;
