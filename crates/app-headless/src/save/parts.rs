//! Pure helpers of the save format: no clock, no files.

/// The pieces a jump of `left` game seconds is run in: each fits a `u32`, they add up to `left`, and a jump that
/// fits is a single piece (so a short step runs exactly as one call would). Zero gives no piece.
pub(super) fn time_chunks(mut left: u64) -> impl Iterator<Item = u32> {
    std::iter::from_fn(move || {
        if left == 0 {
            return None;
        }
        let step = u32::try_from(left).unwrap_or(u32::MAX);
        left -= u64::from(step);
        Some(step)
    })
}

/// A number of a save that must fit sixteen bits; the error names the field.
pub(super) fn narrow_u16(key: &str, value: u64) -> Result<u16, String> {
    u16::try_from(value).map_err(|_| format!("bad {key}: {value} is more than {}", u16::MAX))
}

/// The digest of the generated world tables this binary was built with. A save keeps it, so that a pack
/// added or moved (which gives a trade or a recipe another number) is told from a save of the same data.
pub(super) fn data_id() -> u64 {
    worldgraph::tables::DATA_ID
}
