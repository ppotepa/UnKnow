use super::*;

#[test]
fn zero_and_negative_dimensions_give_empty_surfaces() {
    let mut buffer = Buffer::new(-1, 2);
    Painter::new(&mut buffer).fill(Rect::new(0, 0, 1, 2), 3);
    assert_eq!(buffer.size(), (0, 2));
    assert!(buffer.px.is_empty());
    assert_eq!(Buffer::new(1, 1).px, [0]);
}

#[test]
#[should_panic(expected = "buffer dimensions overflow")]
fn overflowing_buffer_dimensions_are_rejected_before_allocation() {
    let _ = Buffer::new(i32::MAX, 2);
}
