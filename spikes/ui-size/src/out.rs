// Shared by every probe: the frame goes to the file named on the command line,
// so that nothing is optimised away. The same in every program, so it cancels out.
pub fn save(px: &[u8]) {
    let path = std::env::args().nth(1).unwrap_or_else(|| "probe.out".into());
    std::fs::write(path, px).expect("write");
}
pub fn arg_n() -> usize {
    std::env::args().count()
}
