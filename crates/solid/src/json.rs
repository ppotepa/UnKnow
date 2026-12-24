//! Plain data as the mock-up keeps it: descriptions of things, scenes and styles are JSON there and here.
//!
//! A map keeps the order in which its keys were set, as an object in JavaScript does.

#[derive(Clone, Debug, PartialEq)]
pub enum Val {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    List(Vec<Val>),
    Map(Vec<(String, Val)>),
}

impl From<f64> for Val {
    fn from(x: f64) -> Val {
        Val::Num(x)
    }
}
impl From<bool> for Val {
    fn from(x: bool) -> Val {
        Val::Bool(x)
    }
}
impl From<&str> for Val {
    fn from(x: &str) -> Val {
        Val::Str(x.to_string())
    }
}
impl From<String> for Val {
    fn from(x: String) -> Val {
        Val::Str(x)
    }
}
impl<T: Into<Val>> From<Vec<T>> for Val {
    fn from(x: Vec<T>) -> Val {
        Val::List(x.into_iter().map(Into::into).collect())
    }
}
impl<const N: usize> From<[f64; N]> for Val {
    fn from(x: [f64; N]) -> Val {
        Val::List(x.iter().map(|&n| Val::Num(n)).collect())
    }
}

const NOTHING: Val = Val::Null;

impl Val {
    /// An empty map.
    pub fn map() -> Val {
        Val::Map(Vec::new())
    }
    /// The value under a key of a map, or `Null`.
    pub fn at(&self, key: &str) -> &Val {
        match self {
            Val::Map(m) => m.iter().find(|(k, _)| k == key).map_or(&NOTHING, |(_, v)| v),
            _ => &NOTHING,
        }
    }
    pub fn has(&self, key: &str) -> bool {
        matches!(self, Val::Map(m) if m.iter().any(|(k, _)| k == key))
    }
    /// Sets a key of a map: an old key keeps its place, a new one goes to the end.
    pub fn set(&mut self, key: &str, value: impl Into<Val>) -> &mut Val {
        if !matches!(self, Val::Map(_)) {
            *self = Val::map();
        }
        if let Val::Map(m) = self {
            let value = value.into();
            match m.iter_mut().find(|(k, _)| k == key) {
                Some(slot) => slot.1 = value,
                None => m.push((key.to_string(), value)),
            }
        }
        self
    }
    /// Takes a key out of a map.
    pub fn remove(&mut self, key: &str) -> Val {
        if let Val::Map(m) = self {
            if let Some(i) = m.iter().position(|(k, _)| k == key) {
                return m.remove(i).1;
            }
        }
        Val::Null
    }
    /// All of `more` over this map, as `{...this, ...more}`.
    pub fn with(&self, more: &Val) -> Val {
        let mut out = self.clone();
        for (k, v) in more.entries() {
            out.set(k, v.clone());
        }
        out
    }
    pub fn entries(&self) -> &[(String, Val)] {
        match self {
            Val::Map(m) => m,
            _ => &[],
        }
    }
    pub fn list(&self) -> &[Val] {
        match self {
            Val::List(l) => l,
            _ => &[],
        }
    }
    pub fn num(&self) -> Option<f64> {
        match self {
            Val::Num(n) => Some(*n),
            _ => None,
        }
    }
    /// The number, or `other` when this is none.
    pub fn num_or(&self, other: f64) -> f64 {
        self.num().unwrap_or(other)
    }
    pub fn text(&self) -> Option<&str> {
        match self {
            Val::Str(s) => Some(s),
            _ => None,
        }
    }
    /// The number under a key of a map, 0 when there is none: `d.tall` of the mock-up.
    pub fn n(&self, key: &str) -> f64 {
        self.at(key).num_or(0.0)
    }
    /// The text under a key of a map, empty when there is none.
    pub fn s(&self, key: &str) -> &str {
        self.at(key).text().unwrap_or("")
    }
    /// Whether the text under a key is this one: `d.seat === 'round'`.
    pub fn is(&self, key: &str, text: &str) -> bool {
        self.at(key).text() == Some(text)
    }
    pub fn is_null(&self) -> bool {
        matches!(self, Val::Null)
    }
    /// What an `if` in JavaScript would make of it.
    pub fn truthy(&self) -> bool {
        match self {
            Val::Null => false,
            Val::Bool(b) => *b,
            Val::Num(n) => *n != 0.0 && !n.is_nan(),
            Val::Str(s) => !s.is_empty(),
            Val::List(_) | Val::Map(_) => true,
        }
    }
    /// A list of numbers as a fixed row, missing ones 0.
    pub fn row<const N: usize>(&self) -> [f64; N] {
        let l = self.list();
        std::array::from_fn(|i| l.get(i).and_then(Val::num).unwrap_or(0.0))
    }

    /// As `JSON.stringify` writes it, without spaces.
    pub fn write(&self) -> String {
        let mut out = String::new();
        self.write_into(&mut out);
        out
    }
    fn write_into(&self, out: &mut String) {
        match self {
            Val::Null => out.push_str("null"),
            Val::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Val::Num(n) if !n.is_finite() => out.push_str("null"),
            Val::Num(n) => out.push_str(&number(*n)),
            Val::Str(s) => quote(s, out),
            Val::List(l) => {
                out.push('[');
                for (i, v) in l.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    v.write_into(out);
                }
                out.push(']');
            }
            Val::Map(m) => {
                out.push('{');
                for (i, (k, v)) in m.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    quote(k, out);
                    out.push(':');
                    v.write_into(out);
                }
                out.push('}');
            }
        }
    }

    /// Reads JSON; an error says where the text went wrong.
    pub fn parse(text: &str) -> Result<Val, String> {
        let mut r = Reader { s: text.as_bytes(), i: 0 };
        let v = r.value()?;
        r.space();
        if r.i < r.s.len() {
            return Err(r.wrong("text after the value"));
        }
        Ok(v)
    }
}

/// A number as JavaScript writes it into a text: whole numbers without a point.
pub fn number(n: f64) -> String {
    if n == 0.0 {
        "0".to_string()
    } else {
        format!("{n}")
    }
}

fn quote(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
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
}

struct Reader<'a> {
    s: &'a [u8],
    i: usize,
}
impl Reader<'_> {
    fn wrong(&self, what: &str) -> String {
        format!("json: {what} at byte {}", self.i)
    }
    fn space(&mut self) {
        while self.i < self.s.len() && self.s[self.i].is_ascii_whitespace() {
            self.i += 1;
        }
    }
    fn word(&mut self, w: &str, v: Val) -> Result<Val, String> {
        if self.s[self.i..].starts_with(w.as_bytes()) {
            self.i += w.len();
            Ok(v)
        } else {
            Err(self.wrong("an unknown word"))
        }
    }
    fn value(&mut self) -> Result<Val, String> {
        self.space();
        match self.s.get(self.i).copied() {
            None => Err(self.wrong("the text ends")),
            Some(b'n') => self.word("null", Val::Null),
            Some(b't') => self.word("true", Val::Bool(true)),
            Some(b'f') => self.word("false", Val::Bool(false)),
            Some(b'"') => self.string().map(Val::Str),
            Some(b'[') => {
                self.i += 1;
                let mut out = Vec::new();
                loop {
                    self.space();
                    if self.s.get(self.i) == Some(&b']') {
                        self.i += 1;
                        return Ok(Val::List(out));
                    }
                    if !out.is_empty() {
                        self.expect(b',')?;
                    }
                    out.push(self.value()?);
                }
            }
            Some(b'{') => {
                self.i += 1;
                let mut out: Vec<(String, Val)> = Vec::new();
                loop {
                    self.space();
                    if self.s.get(self.i) == Some(&b'}') {
                        self.i += 1;
                        return Ok(Val::Map(out));
                    }
                    if !out.is_empty() {
                        self.expect(b',')?;
                        self.space();
                    }
                    let key = self.string()?;
                    self.space();
                    self.expect(b':')?;
                    let v = self.value()?;
                    match out.iter_mut().find(|(k, _)| *k == key) {
                        Some(slot) => slot.1 = v,
                        None => out.push((key, v)),
                    }
                }
            }
            Some(_) => {
                let from = self.i;
                while self.i < self.s.len() && matches!(self.s[self.i], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E') {
                    self.i += 1;
                }
                std::str::from_utf8(&self.s[from..self.i])
                    .ok()
                    .and_then(|t| t.parse::<f64>().ok())
                    .map(Val::Num)
                    .ok_or_else(|| self.wrong("not a value"))
            }
        }
    }
    fn expect(&mut self, c: u8) -> Result<(), String> {
        if self.s.get(self.i) == Some(&c) {
            self.i += 1;
            Ok(())
        } else {
            Err(self.wrong(&format!("'{}' is missing", c as char)))
        }
    }
    fn string(&mut self) -> Result<String, String> {
        self.expect(b'"')?;
        let mut out = Vec::new();
        loop {
            let c = *self.s.get(self.i).ok_or_else(|| self.wrong("a text never ends"))?;
            self.i += 1;
            match c {
                b'"' => return String::from_utf8(out).map_err(|_| self.wrong("a text is not UTF-8")),
                b'\\' => {
                    let e = *self.s.get(self.i).ok_or_else(|| self.wrong("a text never ends"))?;
                    self.i += 1;
                    let plain = match e {
                        b'n' => '\n',
                        b'r' => '\r',
                        b't' => '\t',
                        b'b' => '\u{8}',
                        b'f' => '\u{c}',
                        b'u' => {
                            let hex = self.s.get(self.i..self.i + 4).and_then(|h| std::str::from_utf8(h).ok());
                            let code = hex.and_then(|h| u32::from_str_radix(h, 16).ok());
                            self.i += 4;
                            code.and_then(char::from_u32).ok_or_else(|| self.wrong("a wrong \\u"))?
                        }
                        other => other as char,
                    };
                    out.extend_from_slice(plain.encode_utf8(&mut [0; 4]).as_bytes());
                }
                c => out.push(c),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_and_writes_the_same() {
        let text = r##"{"kind":"stool","seed":3,"at":[1.5,-2],"lit":true,"own":{"lines":240},"name":"a \"b\"","none":null}"##;
        let v = Val::parse(text).unwrap();
        assert_eq!(v.write(), text);
        assert_eq!(v.at("kind").text(), Some("stool"));
        assert_eq!(v.at("at").row::<2>(), [1.5, -2.0]);
        assert_eq!(v.at("own").at("lines").num(), Some(240.0));
        assert!(v.at("missing").is_null());
    }

    #[test]
    fn a_map_keeps_the_order_of_its_keys() {
        let mut v = Val::map();
        v.set("b", 1.0).set("a", 2.0).set("b", 3.0);
        assert_eq!(v.write(), r#"{"b":3,"a":2}"#);
        let both = v.with(&Val::parse(r#"{"a":5,"c":"x"}"#).unwrap());
        assert_eq!(both.write(), r#"{"b":3,"a":5,"c":"x"}"#);
        assert!(Val::parse("{\"a\":1} x").is_err());
    }
}
