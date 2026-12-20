//! The stored form of a claim: the text it is saved as and read back from, narrow and wide.

use super::*;

pub(super) fn hex(text: &str) -> String {
    const DIGITS: &[u8] = b"0123456789abcdef";
    let mut token = String::with_capacity(text.len() * 2);
    for b in text.bytes() {
        token.push(DIGITS[usize::from(b >> 4)] as char);
        token.push(DIGITS[usize::from(b & 15)] as char);
    }
    token
}

pub(super) fn unhex(token: &str) -> Option<String> {
    if token.len() > 4096 || !token.len().is_multiple_of(2) {
        return None;
    }
    let bytes = token
        .as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok())
        .collect::<Option<Vec<_>>>()?;
    String::from_utf8(bytes).ok()
}

impl Claim {
    /// The message's canonical bytes.
    pub fn hash_into(&self, h: &mut Hash64) {
        h.u32(self.canon.len() as u32).bytes(&self.canon);
    }

    /// The token, version 2: the message's text in hex.
    pub fn encode(&self) -> String {
        hex(&self.msg.spell())
    }

    /// The claim of a token of version 2; none for anything that is not canonical (a token of
    /// version 1, the frame's spelling, is not read any more).
    pub fn decode(token: &str) -> Option<Claim> {
        let text = unhex(token)?;
        if !text.starts_with("mcl1") {
            return None;
        }
        let msg = Message::parse(&text).ok()?;
        if msg.spell() != text {
            return None;
        }
        Claim::try_from_message(&msg).ok()
    }

    /// The wide claim of a canonical token of version 2 (`try_from_message_wide`).
    pub fn decode_wide(token: &str) -> Option<Claim> {
        let text = unhex(token)?;
        if !text.starts_with("mcl1") {
            return None;
        }
        let msg = Message::parse(&text).ok()?;
        if msg.spell() != text {
            return None;
        }
        Claim::try_from_message_wide(&msg).ok()
    }
}
