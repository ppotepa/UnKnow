//! The settings of the screen, kept in `talk.conf` in the current directory.
//! One `key=on|off` per line.

use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    /// After each line said, ask the engine why and print the answer.
    pub why: bool,
    /// Foreground colours on the screen.
    pub colours: bool,
    /// The spinner while the engine thinks (used by the screen of batch B5).
    pub spinner: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            why: false,
            colours: true,
            spinner: true,
        }
    }
}

impl Config {
    /// Lines `key=on|off`. Unknown keys and bad values are ignored; the rest stays default.
    pub fn parse(text: &str) -> Config {
        let mut config = Config::default();
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let value = match value.trim() {
                "on" => true,
                "off" => false,
                _ => continue,
            };
            match key.trim() {
                "why" => config.why = value,
                "colours" => config.colours = value,
                "spinner" => config.spinner = value,
                _ => {}
            }
        }
        config
    }

    pub fn write(&self) -> String {
        format!(
            "why={}\ncolours={}\nspinner={}\n",
            on_off(self.why),
            on_off(self.colours),
            on_off(self.spinner),
        )
    }

    /// A missing or unreadable file gives the default.
    pub fn load(path: &Path) -> Config {
        std::fs::read_to_string(path)
            .map(|text| Config::parse(&text))
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        std::fs::write(path, self.write())
    }
}

fn on_off(value: bool) -> &'static str {
    if value {
        "on"
    } else {
        "off"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_no_why_colours_and_spinner_on() {
        let config = Config::default();
        assert!(!config.why);
        assert!(config.colours);
        assert!(config.spinner);
    }

    #[test]
    fn write_then_parse_gives_the_same_config() {
        for why in [false, true] {
            for colours in [false, true] {
                for spinner in [false, true] {
                    let config = Config { why, colours, spinner };
                    assert_eq!(Config::parse(&config.write()), config);
                }
            }
        }
    }

    #[test]
    fn written_text_is_one_key_per_line() {
        let config = Config {
            why: true,
            colours: false,
            spinner: true,
        };
        assert_eq!(config.write(), "why=on\ncolours=off\nspinner=on\n");
    }

    #[test]
    fn bad_input_is_ignored() {
        let config = Config::parse("why=maybe\ncolours=off\nfoo=on\nnonsense\n  spinner = off  \n");
        assert!(!config.why);
        assert!(!config.colours);
        assert!(!config.spinner);

        assert_eq!(Config::parse(""), Config::default());
        assert_eq!(Config::parse("why=on=on"), Config::default());
    }

    #[test]
    fn a_missing_file_gives_the_default() {
        let path = std::env::temp_dir().join("uknown-talk-missing-talk.conf");
        let _ = std::fs::remove_file(&path);
        assert_eq!(Config::load(&path), Config::default());
    }

    #[test]
    fn save_then_load_round_trips_through_a_file_in_the_temp_dir() {
        let path = std::env::temp_dir().join(format!(
            "uknown-talk-test-{}.conf",
            std::process::id()
        ));
        let config = Config {
            why: true,
            colours: false,
            spinner: false,
        };
        config.save(&path).unwrap();
        assert_eq!(Config::load(&path), config);
        std::fs::remove_file(&path).unwrap();
    }
}
