//! JSON written by hand: the escaping of a string and the two containers the tool prints. A value given to `object` or
//! `array` is already JSON text.

/// A JSON string: quotes, backslashes and control characters escaped.
pub fn string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// A JSON object of `(key, value)` pairs, in the order given.
pub fn object(fields: &[(&str, String)]) -> String {
    let parts: Vec<String> = fields.iter().map(|(key, value)| format!("{}:{}", string(key), value)).collect();
    format!("{{{}}}", parts.join(","))
}

/// A JSON array of values.
pub fn array(items: &[String]) -> String {
    format!("[{}]", items.join(","))
}

/// A JSON string, or `null` when there is no text.
pub fn optional(text: Option<&str>) -> String {
    text.map_or_else(|| "null".to_string(), string)
}

/// A JSON array of strings.
pub fn strings(items: &[String]) -> String {
    let quoted: Vec<String> = items.iter().map(|item| string(item)).collect();
    array(&quoted)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_string_escapes_quote_backslash_and_newline() {
        assert_eq!(string("a\"b\\c\nd"), "\"a\\\"b\\\\c\\nd\"");
    }

    #[test]
    fn an_object_and_an_array_join_their_values() {
        let items = vec![string("x"), "1".to_string()];
        assert_eq!(array(&items), "[\"x\",1]");
        assert_eq!(object(&[("ok", "true".to_string()), ("list", array(&items))]), "{\"ok\":true,\"list\":[\"x\",1]}");
    }
}
