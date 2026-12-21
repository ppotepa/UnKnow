//! The sorted tables the language compiler writes for the lexicon (`form_index.rs`, made by `lingua-compiler`'s
//! `emit/index.rs`): `FORM_INDEX` (spelling, row of `ENTRIES`, place of the form in `forms`), `BY_LEMMA` and `BY_CONCEPT`.
//! Each is sorted by its first column, so a lookup is a binary search.

pub use generated::*;

#[allow(dead_code)]
mod generated {
    include!(concat!(env!("OUT_DIR"), "/form_index.rs"));
}

/// The rows of a table sorted by `key_of` that have the key `key`, in table order.
pub(crate) fn span<'t, T>(table: &'t [T], key: &str, key_of: impl Fn(&T) -> &str) -> &'t [T] {
    let start = table.partition_point(|r| key_of(r) < key);
    let len = table[start..].partition_point(|r| key_of(r) == key);
    &table[start..start + len]
}

#[cfg(test)]
#[path = "index_tests.rs"]
mod tests;
