use super::changes;

#[test]
fn names_the_drives_that_came_and_went() {
    let c_and_e = 0b10100;
    assert_eq!(changes(0b00100, c_and_e), (vec!['E'], vec![]));
    assert_eq!(changes(c_and_e, 0b00100), (vec![], vec!['E']));
    assert_eq!(changes(c_and_e, c_and_e), (vec![], vec![]));
}
