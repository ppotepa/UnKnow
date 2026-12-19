//! The `/` popup under the input: the commands, and the values of the commands that take them.
//! Pure state: the screen asks what is visible for the text in the box.

use crate::protocol::Event;

/// Commands whose arguments are values from the engine (`/choices NAME`).
pub const VALUE_COMMANDS: [&str; 12] = [
    "cast", "add", "remove", "place", "trait", "mood", "leader", "switch", "profile", "wait",
    "to", "load",
];

/// One row of the popup. `insert` is what goes into the box when the row is chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub insert: String,
    pub label: String,
    pub help: String,
}

struct Command {
    /// The name with its slash, as the engine names it.
    name: String,
    args: String,
    help: String,
}

impl Command {
    fn item(&self) -> Item {
        if self.args.is_empty() {
            Item {
                insert: self.name.clone(),
                label: self.name.clone(),
                help: self.help.clone(),
            }
        } else {
            Item {
                insert: format!("{} ", self.name),
                label: format!("{} {}", self.name, self.args),
                help: self.help.clone(),
            }
        }
    }
}

pub struct Popup {
    commands: Vec<Command>,
    /// The command (without slash, lower case) whose values are in `values`.
    value_command: String,
    /// Value and its short label, as the engine gave them.
    values: Vec<(String, String)>,
    selected: usize,
    scroll: usize,
    /// The text at which the popup was closed with Esc.
    dismissed: Option<String>,
}

impl Popup {
    pub const ROWS: usize = 8;

    pub fn new() -> Self {
        Popup {
            commands: Vec::new(),
            value_command: String::new(),
            values: Vec::new(),
            selected: 0,
            scroll: 0,
            dismissed: None,
        }
    }

    /// The commands from `/help`, without `/choices`; `/clear` and `/quit` come last.
    pub fn set_commands(&mut self, events: &[Event]) {
        let mut commands: Vec<Command> = events
            .iter()
            .filter_map(|event| match event {
                Event::Cmd { name, args, help } if name != "/choices" => Some(Command {
                    name: name.clone(),
                    args: args.clone(),
                    help: help.clone(),
                }),
                _ => None,
            })
            .collect();
        commands.push(Command {
            name: "/clear".to_string(),
            args: String::new(),
            help: "clear the screen and the scrollback".to_string(),
        });
        commands.push(Command {
            name: "/quit".to_string(),
            args: String::new(),
            help: "leave the talk".to_string(),
        });
        self.commands = commands;
        self.selected = 0;
        self.scroll = 0;
    }

    /// The values from `/choices NAME`; `command` is the name without slash.
    pub fn set_choices(&mut self, command: &str, events: &[Event]) {
        self.value_command = command.to_ascii_lowercase();
        self.values = events
            .iter()
            .filter_map(|event| match event {
                Event::Choice { value, label } => Some((value.clone(), label.clone())),
                _ => None,
            })
            .collect();
        self.selected = 0;
        self.scroll = 0;
    }

    /// What the popup shows for the text in the box; empty when closed.
    pub fn visible(&self, text: &str) -> Vec<Item> {
        if !text.starts_with('/') || self.dismissed.as_deref() == Some(text) {
            return Vec::new();
        }
        match text.find(' ') {
            Some(space) => {
                let name = text[1..space].to_ascii_lowercase();
                let typed = text[space + 1..].to_lowercase();
                if name != self.value_command || !VALUE_COMMANDS.contains(&name.as_str()) {
                    return Vec::new();
                }
                self.values
                    .iter()
                    .filter(|(value, _)| value.to_lowercase().starts_with(&typed))
                    .map(|(value, label)| Item {
                        insert: format!("/{} {}", self.value_command, value),
                        label: value.clone(),
                        help: label.clone(),
                    })
                    .collect()
            }
            None => {
                let typed = text[1..].to_lowercase();
                self.commands
                    .iter()
                    .filter(|command| command.name[1..].to_lowercase().starts_with(&typed))
                    .map(Command::item)
                    .collect()
            }
        }
    }

    /// The row that Enter or Tab chooses; None when the popup is closed.
    pub fn selected_item(&self, text: &str) -> Option<Item> {
        self.visible(text).into_iter().nth(self.selected)
    }

    pub fn selected(&self) -> usize {
        self.selected
    }

    /// The first visible row among the `visible` items.
    pub fn scroll(&self) -> usize {
        self.scroll
    }

    /// Moves the selection by `delta` rows, wrapping at both ends, and keeps it in view.
    pub fn move_by(&mut self, delta: isize, text: &str) {
        let count = self.visible(text).len();
        if count == 0 {
            return;
        }
        let next = (self.selected as isize + delta).rem_euclid(count as isize) as usize;
        self.selected = next;
        if next < self.scroll {
            self.scroll = next;
        } else if next >= self.scroll + Self::ROWS {
            self.scroll = next + 1 - Self::ROWS;
        }
    }

    /// Called when the text of the box has changed: the selection starts again and a
    /// popup closed with Esc opens again.
    pub fn text_changed(&mut self) {
        self.selected = 0;
        self.scroll = 0;
        self.dismissed = None;
    }

    /// Closes the popup for `text` until the text changes.
    pub fn dismiss(&mut self, text: &str) {
        self.dismissed = Some(text.to_string());
    }
}

impl Default for Popup {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{Engine, FakeEngine};

    fn help_events() -> Vec<Event> {
        FakeEngine::new().send("/help").unwrap()
    }

    fn choice_events(command: &str) -> Vec<Event> {
        FakeEngine::new().send(&format!("/choices {command}")).unwrap()
    }

    fn labels(items: &[Item]) -> Vec<String> {
        items.iter().map(|item| item.label.clone()).collect()
    }

    fn loaded() -> Popup {
        let mut popup = Popup::new();
        popup.set_commands(&help_events());
        popup
    }

    #[test]
    fn closed_without_a_slash() {
        let popup = loaded();
        assert!(popup.visible("").is_empty());
        assert!(popup.visible("who").is_empty());
    }

    #[test]
    fn a_bare_slash_lists_every_command_in_the_engine_order() {
        let popup = loaded();
        let items = popup.visible("/");
        let names: Vec<&str> = items.iter().map(|item| item.insert.trim_end()).collect();
        assert_eq!(names.first(), Some(&"/to"));
        assert_eq!(names.last(), Some(&"/quit"));
        assert!(!names.contains(&"/choices"));
        assert_eq!(names[names.len() - 2], "/clear");
    }

    #[test]
    fn commands_are_filtered_by_prefix_case_insensitively() {
        let popup = loaded();
        assert_eq!(labels(&popup.visible("/WH")), ["/whisper TEXT", "/who", "/why"]);
        assert_eq!(labels(&popup.visible("/cl")), ["/clear"]);
        assert!(popup.visible("/zzz").is_empty());
    }

    #[test]
    fn inserts_add_a_space_only_for_commands_with_arguments() {
        let popup = loaded();
        let why = popup.visible("/why");
        assert_eq!(why[0].insert, "/why");
        assert_eq!(why[0].label, "/why");
        let to = popup.visible("/to");
        assert_eq!(to[0].insert, "/to ");
        assert_eq!(to[0].label, "/to NAME TEXT");
    }

    #[test]
    fn values_follow_the_space_after_a_value_command() {
        let mut popup = loaded();
        popup.set_choices("cast", &choice_events("cast"));
        assert_eq!(labels(&popup.visible("/cast ")), ["keeper", "smith"]);
        assert_eq!(labels(&popup.visible("/cast S")), ["smith"]);
        let items = popup.visible("/cast sm");
        assert_eq!(items[0].insert, "/cast smith");
        assert_eq!(items[0].help, "the smith");
    }

    #[test]
    fn values_of_another_command_stay_closed() {
        let mut popup = loaded();
        popup.set_choices("cast", &choice_events("cast"));
        assert!(popup.visible("/add ").is_empty());
        assert!(popup.visible("/who ").is_empty());
        assert!(popup.visible("/nothing ").is_empty());
    }

    #[test]
    fn a_command_without_engine_values_is_closed_after_its_space() {
        let mut popup = loaded();
        popup.set_choices("place", &choice_events("place"));
        assert!(popup.visible("/place ").is_empty());
    }

    #[test]
    fn nine_items_scroll_and_the_selection_stays_in_view() {
        let mut popup = Popup::new();
        let events: Vec<Event> = (1..=9)
            .map(|n| Event::Cmd {
                name: format!("/c{n}"),
                args: String::new(),
                help: format!("command {n}"),
            })
            .collect();
        popup.set_commands(&events);
        // /c1 to /c9 and /clear: ten rows, so two of them are out of the eight-row window.
        let text = "/c";
        assert_eq!(popup.visible(text).len(), 10);

        for _ in 0..Popup::ROWS {
            popup.move_by(1, text);
        }
        assert_eq!(popup.selected(), Popup::ROWS);
        assert_eq!(popup.scroll(), 1);

        popup.move_by(1, text);
        assert_eq!(popup.selected(), 9);
        assert_eq!(popup.scroll(), 2);
        assert_eq!(popup.selected_item(text).unwrap().insert, "/clear");
    }

    #[test]
    fn selection_wraps_both_ways() {
        let mut popup = loaded();
        let text = "/wh";
        let count = popup.visible(text).len();
        popup.move_by(-1, text);
        assert_eq!(popup.selected(), count - 1);
        popup.move_by(1, text);
        assert_eq!(popup.selected(), 0);
    }

    #[test]
    fn text_changed_resets_the_selection_and_reopens_after_esc() {
        let mut popup = loaded();
        popup.move_by(2, "/wh");
        assert_eq!(popup.selected(), 2);
        popup.text_changed();
        assert_eq!(popup.selected(), 0);
        assert_eq!(popup.scroll(), 0);

        popup.dismiss("/wh");
        assert!(popup.visible("/wh").is_empty());
        popup.text_changed();
        assert!(!popup.visible("/wh").is_empty());
    }

    #[test]
    fn dismissing_is_for_one_text_only() {
        let mut popup = loaded();
        popup.dismiss("/wh");
        assert!(!popup.visible("/who").is_empty());
    }
}
