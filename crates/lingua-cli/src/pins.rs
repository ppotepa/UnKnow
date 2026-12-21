//! `languages/en/examples.tsv`: the engine's recorded answer to each example, as the test that records it wrote it. Only the
//! rows whose source is `table` are the catalogue's; the other sources are read past. The columns are `source`, `id`,
//! `level`, `line`, `state`, `act`, `mcl`, where `id` is the area and the name of a catalogue row joined by `/`.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// One recorded answer of the engine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pin {
    /// `read`, `weak` or `none`.
    pub state: String,
    pub act: String,
    pub mcl: String,
}

/// The recorded answers of the catalogue, by `(id, level, line)`.
pub struct Pins {
    rows: BTreeMap<(String, String, String), Pin>,
}

impl Pins {
    /// Reads the file. A file that cannot be read, or a table row that is malformed, is an error with its reason.
    pub fn read(path: &Path) -> Result<Pins, String> {
        let text = fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        Pins::parse(&text).map_err(|message| format!("{}: {message}", path.display()))
    }

    /// Reads the text. Rows of other sources, the header and blank lines are skipped.
    pub fn parse(text: &str) -> Result<Pins, String> {
        let mut rows = BTreeMap::new();
        for (index, text_line) in text.lines().enumerate() {
            let fields: Vec<&str> = text_line.split('\t').collect();
            if fields.first() != Some(&"table") {
                continue;
            }
            let at = index + 1;
            if fields.len() != 7 {
                return Err(format!("line {at}: a table row has 7 columns, not {}", fields.len()));
            }
            if !matches!(fields[4], "read" | "weak" | "none") {
                return Err(format!("line {at}: state {} is not read, weak or none", fields[4]));
            }
            let key = (fields[1].to_string(), fields[2].to_string(), fields[3].to_string());
            let pin = Pin { state: fields[4].to_string(), act: fields[5].to_string(), mcl: fields[6].to_string() };
            if rows.insert(key, pin).is_some() {
                return Err(format!("line {at}: {} at level {} is recorded twice", fields[1], fields[2]));
            }
        }
        Ok(Pins { rows })
    }

    /// The recorded answer of a catalogue row, found by its area and name, its level and its example line.
    pub fn find(&self, area: &str, name: &str, level: &str, example: &str) -> Option<&Pin> {
        self.rows.get(&(format!("{area}/{name}"), level.to_string(), example.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "source\tid\tlevel\tline\tstate\tact\tmcl\n\
        table\tfunction/greeting\tA1\tHello.\tread\tGreet\tmcl1 Greet\n\
        battery\tfunction/greeting\tA1\tHello.\tnone\tGreet\tmcl1 Greet\n\
        table\tact/no thanks\tA1\tNo, thanks.\tweak\tRefuse\tmcl1 Refuse\n";

    #[test]
    fn only_table_rows_are_read_and_found_by_area_name_level_and_line() {
        let pins = Pins::parse(TEXT).unwrap();
        let greeting = pins.find("function", "greeting", "A1", "Hello.").unwrap();
        assert_eq!(greeting, &Pin { state: "read".into(), act: "Greet".into(), mcl: "mcl1 Greet".into() });
        assert_eq!(pins.find("act", "no thanks", "A1", "No, thanks.").unwrap().state, "weak");
        assert!(pins.find("function", "greeting", "A2", "Hello.").is_none());
        assert!(pins.find("function", "greeting", "A1", "Hi.").is_none());
    }

    #[test]
    fn a_malformed_table_row_is_an_error() {
        assert!(Pins::parse("table\tx/y\tA1\tHi.\tread\tGreet\n").is_err());
        assert!(Pins::parse("table\tx/y\tA1\tHi.\tyes\tGreet\tmcl1\n").is_err());
        let twice = "table\tx/y\tA1\tHi.\tread\tGreet\tmcl1\ntable\tx/y\tA1\tHi.\tnone\tGreet\tmcl1\n";
        assert!(Pins::parse(twice).is_err());
    }
}
