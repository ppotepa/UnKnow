//! Reading a spelled frame back.

use kernel::{PersonId, PlaceId};

use crate::frame::{Frame, Mode};
use crate::parts::{Ref, Thing, When, Where};
use crate::verb::{Role, Verb};

impl Frame {
    /// Stable token for a nested decision record. Hex protects the delimiters
    /// of the enclosing format while reusing the canonical ID spelling.
    pub fn encode(&self) -> String {
        const DIGITS: &[u8] = b"0123456789abcdef";
        let text = self.spell();
        let mut token = String::with_capacity(text.len() * 2);
        for b in text.bytes() {
            token.push(DIGITS[usize::from(b >> 4)] as char);
            token.push(DIGITS[usize::from(b & 15)] as char);
        }
        token
    }

    /// Read an encoded frame without byte-indexing arbitrary Unicode text.
    pub fn decode(token: &str) -> Option<Frame> {
        if token.len() > 1024 || !token.len().is_multiple_of(2) { return None; }
        let bytes = token.as_bytes().as_chunks::<2>().0.iter()
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok())
            .collect::<Option<Vec<_>>>()?;
        let frame = Self::parse(std::str::from_utf8(&bytes).ok()?)?;
        (frame.encode() == token).then_some(frame)
    }

    /// Reads one spelled frame (as `spell` writes it) back exactly. Returns
    /// none for anything malformed: unbalanced brackets, an unknown verb or
    /// role, a role the verb does not take, a repeated role, trailing text.
    pub fn parse(text: &str) -> Option<Frame> {
        let mut p = Parser { s: text, i: 0 };
        let f = p.frame()?;
        p.ws();
        (p.i == text.len()).then_some(f)
    }
}

struct Parser<'a> {
    s: &'a str,
    i: usize,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<u8> {
        self.s.as_bytes().get(self.i).copied()
    }

    fn ws(&mut self) {
        while self.peek() == Some(b' ') {
            self.i += 1;
        }
    }

    fn eat(&mut self, c: u8) -> Option<()> {
        (self.peek() == Some(c)).then(|| self.i += 1)
    }

    fn word(&mut self) -> Option<&'a str> {
        let start = self.i;
        while self.peek().is_some_and(|c| c.is_ascii_alphanumeric() || c == b'-') {
            self.i += 1;
        }
        (self.i > start).then(|| &self.s[start..self.i])
    }

    /// A word, with one bracketed word after it when there is one: `near(p4)`.
    fn atom(&mut self) -> Option<&'a str> {
        let start = self.i;
        self.word()?;
        if self.eat(b'(').is_some() {
            self.word()?;
            self.eat(b')')?;
        }
        Some(&self.s[start..self.i])
    }

    fn frame(&mut self) -> Option<Frame> {
        let w = self.word()?;
        let mode = match w {
            "not" => Mode::Not,
            "maybe" => Mode::Maybe,
            "askif" => Mode::AsksIf,
            "wants" | "ask" => return self.with_arg(w),
            _ => return self.call(w),
        };
        self.eat(b'(')?;
        let f = self.bare()?.mode(mode);
        self.eat(b')')?;
        Some(f)
    }

    /// `wants(REF frame)` or `ask(ROLE frame)`.
    fn with_arg(&mut self, w: &str) -> Option<Frame> {
        self.eat(b'(')?;
        let arg = self.atom()?;
        self.ws();
        let mode = if w == "wants" { Mode::Wants(parse_ref(arg)?) } else { Mode::Asks(Role::from_name(arg)?) };
        let f = self.bare()?.mode(mode);
        self.eat(b')')?;
        Some(f)
    }

    fn bare(&mut self) -> Option<Frame> {
        let w = self.word()?;
        self.call(w)
    }

    /// `verb(role:value role:value)`, the verb word already read.
    fn call(&mut self, verb: &str) -> Option<Frame> {
        let verb = Verb::from_name(verb)?;
        let mut f = Frame::new(verb);
        let mut seen = Vec::new();
        self.eat(b'(')?;
        loop {
            self.ws();
            if self.eat(b')').is_some() {
                return Some(f);
            }
            let role = Role::from_name(self.word()?)?;
            self.eat(b':')?;
            if !verb.takes(role) || seen.contains(&role) {
                return None;
            }
            seen.push(role);
            let v = self.atom()?;
            set_role(&mut f, role, v)?;
        }
    }
}

fn set_role(f: &mut Frame, role: Role, v: &str) -> Option<()> {
    match role {
        Role::Agent => f.agent = parse_ref(v)?,
        Role::Patient => f.patient = parse_ref(v)?,
        Role::Thing => f.thing = parse_thing(v)?,
        Role::Place => f.place = parse_where(v)?,
        Role::Time => f.time = parse_when(v)?,
    }
    Some(())
}

/// A number made of digits only.
fn num<T: std::str::FromStr>(s: &str) -> Option<T> {
    if s.is_empty() || !s.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

fn parse_ref(s: &str) -> Option<Ref> {
    match s {
        "unknown" => Some(Ref::Unknown),
        "someone" => Some(Ref::Someone),
        "town" => Some(Ref::Town),
        "some-beast" => Some(Ref::SomeBeast),
        "unspecified" => Some(Ref::Unspecified),
        _ => {
            if let Some(n) = s.strip_prefix("kind") {
                num(n).map(Ref::Kind)
            } else if let Some(n) = s.strip_prefix("beast") {
                num(n).map(Ref::Beast)
            } else {
                s.strip_prefix('P').and_then(num).map(|n| Ref::Person(PersonId(n)))
            }
        }
    }
}

/// The number inside `name(pN)` or `name(dN)`.
fn bracketed<'a>(s: &'a str, name: &str, tag: char) -> Option<&'a str> {
    let inner = s.strip_prefix(name)?.strip_prefix('(')?.strip_suffix(')')?;
    inner.strip_prefix(tag)
}

fn parse_where(s: &str) -> Option<Where> {
    match s {
        "unknown" => return Some(Where::Unknown),
        "outside" => return Some(Where::Outside),
        "intown" => return Some(Where::InTown),
        _ => {}
    }
    if let Some(n) = s.strip_prefix("wild") {
        return num::<u8>(n).filter(|d| *d < 8).map(Where::Wild);
    }
    if let Some(n) = bracketed(s, "near", 'p') {
        return num(n).map(|n| Where::Near(PlaceId(n)));
    }
    bracketed(s, "at", 'p').and_then(num).map(|n| Where::At(PlaceId(n)))
}

fn parse_when(s: &str) -> Option<When> {
    match s {
        "unknown" => return Some(When::Unknown),
        "longago" => return Some(When::LongAgo),
        "lately" => return Some(When::Lately),
        _ => {}
    }
    if let Some(n) = bracketed(s, "about", 'd') {
        return num(n).map(When::About);
    }
    s.strip_prefix('d').and_then(num).map(When::Day)
}

fn parse_thing(s: &str) -> Option<Thing> {
    match s {
        "none" | "unknown" => return Some(Thing::None),
        "fields" => return Some(Thing::Fields),
        "stores" => return Some(Thing::Stores),
        "help" => return Some(Thing::Help),
        "work" => return Some(Thing::Work),
        _ => {}
    }
    if let Some(n) = s.strip_prefix("item") {
        num(n).map(Thing::Item)
    } else if let Some(n) = s.strip_prefix("coins") {
        num(n).map(Thing::Coins)
    } else {
        s.strip_prefix("feeling").and_then(num).map(Thing::Feeling)
    }
}
