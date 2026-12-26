use super::{Language, pick};

#[test]
fn fills_values_in_the_chosen_language() {
    let name = "a.pdf";
    let say = |language| pick(language, || format!("{name} tidak ada"), || format!("{name} does not exist"));
    assert_eq!(say(Language::Id), "a.pdf tidak ada");
    assert_eq!(say(Language::En), "a.pdf does not exist");
}

#[test]
fn speaks_english_until_told_otherwise() {
    assert_eq!(Language::default(), Language::En);
    assert_eq!(super::current(), Language::En);
}
