use super::{Area, split};

#[test]
fn splits_the_screen_without_a_gap() {
    let screen = Area { left: -1920, top: 0, right: 0, bottom: 1040 };
    let (left, right) = split(screen, 60);
    assert_eq!(left, Area { right: -768, ..screen });
    assert_eq!(right, Area { left: -768, ..screen });
}
