use super::{Area, Direction, split};

#[test]
fn splits_the_screen_without_a_gap() {
    let screen = Area { left: -1920, top: 0, right: 0, bottom: 1040 };
    let (left, right) = split(screen, Direction::Columns, 60);
    assert_eq!(left, Area { right: -768, ..screen });
    assert_eq!(right, Area { left: -768, ..screen });
}

#[test]
fn splits_the_screen_into_rows() {
    let screen = Area { left: 0, top: 0, right: 1920, bottom: 1000 };
    let (top, bottom) = split(screen, Direction::Rows, 30);
    assert_eq!(top, Area { bottom: 300, ..screen });
    assert_eq!(bottom, Area { top: 300, ..screen });
}
