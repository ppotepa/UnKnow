//! A PNG writer for pictures of the palettes. It writes stored (uncompressed) deflate blocks, so
//! it needs no outside code; the reference sheet is small enough for that.

/// Encodes 8-bit RGB pixels, `w` by `h`, rows from the top, as a PNG file.
pub fn encode_rgb(w: u32, h: u32, rgb: &[u8]) -> Vec<u8> {
    assert!(w > 0 && h > 0, "a picture needs pixels");
    assert_eq!(rgb.len(), (w * h * 3) as usize, "pixel count does not match the size");
    // Each row starts with filter type 0 (none).
    let mut raw = Vec::with_capacity(h as usize * (w as usize * 3 + 1));
    for row in rgb.chunks(w as usize * 3) {
        raw.push(0);
        raw.extend_from_slice(row);
    }
    // A zlib stream of stored blocks of at most 65535 bytes each.
    let mut z = vec![0x78, 0x01];
    let mut blocks = raw.chunks(65535).peekable();
    while let Some(block) = blocks.next() {
        let last = blocks.peek().is_none();
        let n = block.len() as u16;
        z.push(u8::from(last));
        z.extend_from_slice(&n.to_le_bytes());
        z.extend_from_slice(&(!n).to_le_bytes());
        z.extend_from_slice(block);
    }
    z.extend_from_slice(&adler32(&raw).to_be_bytes());

    let mut out = vec![137, 80, 78, 71, 13, 10, 26, 10];
    let mut header = Vec::with_capacity(13);
    header.extend_from_slice(&w.to_be_bytes());
    header.extend_from_slice(&h.to_be_bytes());
    // Bit depth 8, colour type 2 (RGB), compression 0, filter 0, no interlace.
    header.extend_from_slice(&[8, 2, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &header);
    chunk(&mut out, b"IDAT", &z);
    chunk(&mut out, b"IEND", &[]);
    out
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let start = out.len();
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let crc = crc32(&out[start..]);
    out.extend_from_slice(&crc.to_be_bytes());
}

fn crc32(data: &[u8]) -> u32 {
    let mut c = 0xFFFF_FFFFu32;
    for &b in data {
        c ^= b as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
        }
    }
    !c
}

fn adler32(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for &x in data {
        a = (a + x as u32) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checksums_have_their_known_values() {
        assert_eq!(adler32(b"Wikipedia"), 0x11E6_0398);
        assert_eq!(crc32(b"IEND"), 0xAE42_6082);
    }

    #[test]
    fn a_picture_starts_with_the_signature_and_ends_with_iend() {
        let rgb: Vec<u8> = (0..3 * 5 * 4).map(|i| i as u8).collect();
        let png = encode_rgb(5, 4, &rgb);
        assert_eq!(&png[..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
        assert_eq!(&png[png.len() - 8..], b"IEND\xAE\x42\x60\x82");
        assert_eq!(&png[16..20], &5u32.to_be_bytes());
        assert_eq!(&png[20..24], &4u32.to_be_bytes());
    }

    #[test]
    fn a_picture_larger_than_one_block_is_split() {
        let (w, h) = (300u32, 200u32);
        let rgb = vec![7u8; (w * h * 3) as usize];
        let png = encode_rgb(w, h, &rgb);
        assert!(png.len() > (w * h * 3) as usize);
        assert_eq!(&png[png.len() - 8..], b"IEND\xAE\x42\x60\x82");
    }
}
