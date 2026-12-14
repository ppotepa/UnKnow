//! The program without any interface library: a frame, one filled box, written out.
#[path = "../out.rs"]
mod out;
fn main() {
    let mut px = vec![5u8; 640 * 480];
    let n = out::arg_n();
    for y in 100..200 + n {
        px[y * 640 + 100..y * 640 + 300].fill(2);
    }
    out::save(&px);
}
