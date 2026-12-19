//! The settings panel: the engine's `Opt` rows, then the screen's own rows. Pure state; the
//! app turns the outcome of a key into actions.

use ratatui::crossterm::event::KeyCode;

use crate::config::Config;
use crate::protocol::Event;

/// The screen's own rows, after the engine's.
const SCREEN_ROWS: [&str; 3] = ["why line", "colours", "spinner"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub key: String,
    pub value: String,
    pub choices: Vec<String>,
    /// True for the screen's own rows (kept in `Config`), false for the engine's.
    pub screen: bool,
}

/// What a key asks the app to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Nothing,
    /// Esc: the panel closes.
    Close,
    /// An engine row changed: send this line, then ask for the settings again.
    Send(String),
    /// A screen row changed: toggle it in `Config` and save.
    Screen(String),
    /// An engine row without choices: the panel closes and this goes into the box.
    Type(String),
}

pub struct Panel {
    engine: Vec<Row>,
    selected: usize,
    scroll: usize,
}

impl Panel {
    /// Rows that fit beside the title and the hint line of the panel.
    pub const ROWS: usize = 9;

    pub fn new(events: &[Event]) -> Self {
        Panel {
            engine: engine_rows(events),
            selected: 0,
            scroll: 0,
        }
    }

    /// New engine rows; the selection stays where it was, kept inside the list.
    pub fn refresh(&mut self, events: &[Event]) {
        self.engine = engine_rows(events);
        self.selected = self.selected.min(self.count() - 1);
        self.scroll = self.scroll.min(self.selected);
    }

    /// The engine's rows, then the screen's rows with their values from `config`.
    pub fn rows(&self, config: &Config) -> Vec<Row> {
        let mut rows = self.engine.clone();
        for key in SCREEN_ROWS {
            rows.push(Row {
                key: key.to_string(),
                value: on_off(screen_value(config, key)).to_string(),
                choices: vec!["on".to_string(), "off".to_string()],
                screen: true,
            });
        }
        rows
    }

    pub fn selected(&self) -> usize {
        self.selected
    }

    /// The first visible row.
    pub fn scroll(&self) -> usize {
        self.scroll
    }

    pub fn on_key(&mut self, code: KeyCode, config: &Config) -> Outcome {
        match code {
            KeyCode::Up => {
                self.move_by(-1);
                Outcome::Nothing
            }
            KeyCode::Down => {
                self.move_by(1);
                Outcome::Nothing
            }
            KeyCode::Esc => Outcome::Close,
            KeyCode::Enter => {
                let rows = self.rows(config);
                let Some(row) = rows.get(self.selected) else {
                    return Outcome::Nothing;
                };
                if row.screen {
                    Outcome::Screen(row.key.clone())
                } else if row.choices.is_empty() {
                    Outcome::Type(format!("/{} ", row.key))
                } else {
                    let next = next_choice(&row.value, &row.choices);
                    Outcome::Send(format!("/{} {}", row.key, next))
                }
            }
            _ => Outcome::Nothing,
        }
    }

    fn count(&self) -> usize {
        self.engine.len() + SCREEN_ROWS.len()
    }

    /// Moves the selection, wrapping at both ends, and keeps it in view.
    fn move_by(&mut self, delta: isize) {
        let count = self.count() as isize;
        self.selected = (self.selected as isize + delta).rem_euclid(count) as usize;
        if self.selected < self.scroll {
            self.scroll = self.selected;
        } else if self.selected >= self.scroll + Self::ROWS {
            self.scroll = self.selected + 1 - Self::ROWS;
        }
    }
}

/// Changes the screen row `key` of the panel in `config`; other keys change nothing.
pub fn toggle_screen_row(config: &mut Config, key: &str) {
    match key {
        "why line" => config.why = !config.why,
        "colours" => config.colours = !config.colours,
        "spinner" => config.spinner = !config.spinner,
        _ => {}
    }
}

fn engine_rows(events: &[Event]) -> Vec<Row> {
    events
        .iter()
        .filter_map(|event| match event {
            Event::Opt {
                key,
                value,
                choices,
            } => Some(Row {
                key: key.clone(),
                value: value.clone(),
                choices: choices.clone(),
                screen: false,
            }),
            _ => None,
        })
        .collect()
}

fn screen_value(config: &Config, key: &str) -> bool {
    match key {
        "why line" => config.why,
        "colours" => config.colours,
        _ => config.spinner,
    }
}

fn on_off(value: bool) -> &'static str {
    if value {
        "on"
    } else {
        "off"
    }
}

/// The choice after `value`, wrapping; the first choice when `value` is not one of them.
fn next_choice(value: &str, choices: &[String]) -> String {
    let next = match choices.iter().position(|choice| choice == value) {
        Some(index) => (index + 1) % choices.len(),
        None => 0,
    };
    choices[next].clone()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{Engine, FakeEngine};

    fn settings_events() -> Vec<Event> {
        FakeEngine::new().send("/settings").unwrap()
    }

    fn panel() -> Panel {
        Panel::new(&settings_events())
    }

    #[test]
    fn rows_are_the_engine_rows_then_the_screen_rows() {
        let rows = panel().rows(&Config::default());
        let keys: Vec<&str> = rows.iter().map(|row| row.key.as_str()).collect();
        assert_eq!(
            keys,
            [
                "seed",
                "profile",
                "time",
                "place",
                "leader",
                "switch ladder",
                "switch focus",
                "why line",
                "colours",
                "spinner",
            ]
        );
        assert!(!rows[0].screen);
        assert!(rows[7..].iter().all(|row| row.screen));
    }

    #[test]
    fn screen_rows_show_the_config() {
        let config = Config {
            why: true,
            colours: false,
            spinner: true,
        };
        let rows = panel().rows(&config);
        assert_eq!(rows[7].value, "on");
        assert_eq!(rows[8].value, "off");
        assert_eq!(rows[9].value, "on");
    }

    #[test]
    fn up_and_down_wrap_and_scroll() {
        let mut panel = panel();
        let config = Config::default();
        assert_eq!(panel.on_key(KeyCode::Up, &config), Outcome::Nothing);
        assert_eq!(panel.selected(), 9);
        assert_eq!(panel.scroll(), 1);
        panel.on_key(KeyCode::Down, &config);
        assert_eq!(panel.selected(), 0);
        assert_eq!(panel.scroll(), 0);
    }

    #[test]
    fn enter_on_an_engine_row_with_choices_sends_the_next_choice() {
        let mut panel = panel();
        let config = Config::default();
        panel.on_key(KeyCode::Down, &config);
        assert_eq!(
            panel.on_key(KeyCode::Enter, &config),
            Outcome::Send("/profile dev".to_string())
        );
        // The last choice wraps to the first one.
        assert_eq!(
            Panel::new(&[Event::Opt {
                key: "profile".to_string(),
                value: "dev".to_string(),
                choices: vec!["full".to_string(), "dev".to_string()],
            }])
            .on_key(KeyCode::Enter, &config),
            Outcome::Send("/profile full".to_string())
        );
    }

    #[test]
    fn enter_on_an_engine_row_without_choices_types_its_command() {
        let mut panel = panel();
        let config = Config::default();
        assert_eq!(
            panel.on_key(KeyCode::Enter, &config),
            Outcome::Type("/seed ".to_string())
        );
        panel.on_key(KeyCode::Down, &config);
        panel.on_key(KeyCode::Down, &config);
        assert_eq!(
            panel.on_key(KeyCode::Enter, &config),
            Outcome::Type("/time ".to_string())
        );
    }

    #[test]
    fn switch_rows_keep_the_space_in_their_key() {
        let mut panel = panel();
        let config = Config::default();
        for _ in 0..5 {
            panel.on_key(KeyCode::Down, &config);
        }
        assert_eq!(
            panel.on_key(KeyCode::Enter, &config),
            Outcome::Send("/switch ladder off".to_string())
        );
    }

    #[test]
    fn enter_on_a_screen_row_asks_for_a_toggle() {
        let mut panel = panel();
        let config = Config::default();
        for _ in 0..7 {
            panel.on_key(KeyCode::Down, &config);
        }
        assert_eq!(
            panel.on_key(KeyCode::Enter, &config),
            Outcome::Screen("why line".to_string())
        );
    }

    #[test]
    fn toggle_changes_only_the_named_screen_row() {
        let mut config = Config::default();
        toggle_screen_row(&mut config, "why line");
        assert!(config.why);
        toggle_screen_row(&mut config, "colours");
        assert!(!config.colours);
        toggle_screen_row(&mut config, "spinner");
        assert!(!config.spinner);
        toggle_screen_row(&mut config, "seed");
        assert_eq!(
            config,
            Config {
                why: true,
                colours: false,
                spinner: false,
            }
        );
    }

    #[test]
    fn esc_closes_and_other_keys_do_nothing() {
        let mut panel = panel();
        let config = Config::default();
        assert_eq!(panel.on_key(KeyCode::Esc, &config), Outcome::Close);
        assert_eq!(panel.on_key(KeyCode::Char('x'), &config), Outcome::Nothing);
        assert_eq!(panel.on_key(KeyCode::Left, &config), Outcome::Nothing);
    }

    #[test]
    fn refresh_keeps_the_selection_inside_the_list() {
        let mut panel = panel();
        let config = Config::default();
        for _ in 0..9 {
            panel.on_key(KeyCode::Down, &config);
        }
        assert_eq!(panel.selected(), 9);
        panel.refresh(&[]);
        assert_eq!(panel.selected(), 2);
    }
}
