//! A PNG with its picture stored as it is: deflate blocks without compression, the CRC-32 of each chunk and the
//! Adler-32 of the stream, written by hand.

/// The largest piece one stored deflate block holds.
const BLOCK: usize = 0xffff;

fn crc32(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(!0_u32, |c, &b| (0..8).fold(c ^ u32::from(b), |c, _| (c >> 1) ^ (0xedb8_8320 & (c & 1).wrapping_neg())))
}

fn adler32(bytes: &[u8]) -> u32 {
    let (mut a, mut b) = (1_u32, 0_u32);
    for piece in bytes.chunks(5000) {
        for &x in piece {
            a += u32::from(x);
            b += a;
        }
        (a, b) = (a % 65521, b % 65521);
    }
    (b << 16) | a
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend((data.len() as u32).to_be_bytes());
    let from = out.len();
    out.extend(kind);
    out.extend(data);
    let crc = crc32(&out[from..]);
    out.extend(crc.to_be_bytes());
}

/// A PNG of `w` by `h` points, four bytes a point (red, green, blue, opacity).
pub fn png(rgba: &[u8], w: usize, h: usize) -> Vec<u8> {
    let raw: Vec<u8> = rgba.chunks(w * 4).take(h).flat_map(|row| std::iter::once(0).chain(row.iter().copied())).collect();
    let mut stream = vec![0x78, 0x01];
    let count = raw.len().div_ceil(BLOCK);
    for (n, piece) in raw.chunks(BLOCK).enumerate() {
        let len = piece.len() as u16;
        stream.push(u8::from(n + 1 == count));
        stream.extend(len.to_le_bytes());
        stream.extend((!len).to_le_bytes());
        stream.extend(piece);
    }
    stream.extend(adler32(&raw).to_be_bytes());
    let mut head = Vec::new();
    head.extend((w as u32).to_be_bytes());
    head.extend((h as u32).to_be_bytes());
    head.extend([8, 6, 0, 0, 0]);
    let mut out = vec![137, 80, 78, 71, 13, 10, 26, 10];
    chunk(&mut out, b"IHDR", &head);
    chunk(&mut out, b"IDAT", &stream);
    chunk(&mut out, b"IEND", &[]);
    out
}
